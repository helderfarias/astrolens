package ui

import (
	"context"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/dialog"
	"fyne.io/fyne/v2/widget"

	"github.com/helderfaris/astrolens/internal/viewer"
)

var categories = []struct {
	state        viewer.Rating
	title, label string
	key          fyne.KeyName
}{
	{viewer.Approved, "Aprovadas", "A  Aprovar", fyne.KeyA},
	{viewer.Rejected, "Rejeitadas", "R  Rejeitar", fyne.KeyR},
	{viewer.Neutral, "Neutras", "U  Neutra", fyne.KeyU},
	{viewer.Favorite, "Favoritas", "F  Favorita", fyne.KeyF},
}

type triage struct {
	ratings                             viewer.Review
	configDir                           string
	visible                             []int
	filter                              *widget.Select
	buttons                             []*widget.Button
	export, approveAll                  *widget.Button
	exporting, closed, closeAfterExport bool
	cancelExport                        context.CancelFunc
}

func (w *Window) triageControls() fyne.CanvasObject {

	if root, err := os.UserConfigDir(); err == nil {
		w.configDir = filepath.Join(root, "AstroLens", "reviews")
	}
	options := []string{"Todas"}
	grid := container.NewGridWithColumns(2)
	for _, category := range categories {
		options = append(options, category.title)
		b := widget.NewButton(category.label, func() { w.rate(category.state) })
		b.Disable()
		w.buttons = append(w.buttons, b)
		grid.Add(b)
	}
	w.filter = &widget.Select{Options: options, Selected: "Todas", PlaceHolder: "Classificação", OnChanged: func(string) {
		if len(w.rows) > 0 {
			w.stopPlay()
			w.Canvas().Unfocus()
			w.refilter()
		}
	}}
	w.filter.ExtendBaseWidget(w.filter)
	w.export = widget.NewButton("Exportar…", w.chooseExport)
	w.export.Disable()

	w.approveAll = widget.NewButton("Aprovar todas…", w.confirmApproval)
	w.approveAll.Disable()
	return container.NewVBox(grid, w.approveAll, w.export)
}

func (w *Window) rating(i int) viewer.Rating {
	return w.ratings.Get(w.session.Paths[i])
}

func (w *Window) updateMark() {

	for j, b := range w.buttons {
		b.Importance = widget.MediumImportance
		if len(w.visible) == 0 || w.session.Index < 0 {
			b.Disable()
		} else {
			b.Enable()
			if w.rating(w.session.Index) == categories[j].state {
				b.Importance = widget.HighImportance
			}
		}
		b.Refresh()
	}
	if len(w.rows) == 0 || w.exporting {
		w.export.Disable()
		w.approveAll.Disable()
	} else {
		w.export.Enable()
		w.approveAll.Enable()
	}
}

func (w *Window) rate(state viewer.Rating) {

	if len(w.visible) == 0 || w.session.Index < 0 {
		return
	}
	w.stopPlay()
	w.Canvas().Unfocus()
	i := w.session.Index
	if err := w.ratings.Set(w.session.Paths[i], state); err != nil {
		dialog.ShowError(err, w)
		return
	}
	w.refilter()
}

func (w *Window) refilter() {

	i := w.session.Index
	w.visible = nil
	for j := range w.rows {
		filter := w.filter.SelectedIndex()
		if (filter <= 0 || w.rating(j) == categories[filter-1].state) && w.matches(w.rows[j]) {
			w.visible = append(w.visible, j)
		}
	}
	w.list.UnselectAll()
	w.list.Refresh()
	w.updateChart()
	w.updateMark()
	if len(w.visible) == 0 {
		w.cancel()
		w.session.Index = -1
		w.frame = nil
		w.vp.pic.Hide()
		w.message.SetText("Nenhuma exposição neste filtro")
		w.message.Show()
		w.name.SetText(w.filter.Selected)
		w.position.SetText("0 / 0")
		w.summary.SetText("—")
		w.metadata.SetText("")
		w.details.SetText("")
		w.pixel.SetText("")
		w.zoom.SetText("")
		w.debayer.Disable()
		w.header()
		w.low.SetText("")
		w.high.SetText("")
		w.hist.Hide()
		return
	}
	w.hist.Show()
	pos, found := slices.BinarySearch(w.visible, i)
	if !found {
		w.selectFrame(w.visible[min(pos, len(w.visible)-1)])
		return
	}
	w.list.Select(pos)
	w.list.ScrollTo(pos)
	w.position.SetText(fmt.Sprintf("%d / %d", pos+1, len(w.visible)))
}

func (w *Window) chooseExport() {

	w.stopPlay()
	checks := container.NewVBox(widget.NewLabel("Copiar originais da sessão por classificação"))
	boxes := make([]*widget.Check, len(categories))
	for i, c := range categories {
		n := len(w.ratings.Select(w.session.Paths, c.state))
		b := widget.NewCheck(fmt.Sprintf("%s  ·  %d", c.title, n), nil)
		if n == 0 {
			b.Disable()
		} else {
			b.SetChecked(c.state == viewer.Approved)
		}
		checks.Add(b)
		boxes[i] = b
	}
	checks.Add(widget.NewLabel("Arquivos existentes serão ignorados."))
	dialog.NewCustomConfirm("Exportar FITS", "Escolher pasta", "Cancelar", checks, func(ok bool) {
		if !ok {
			return
		}
		var states []viewer.Rating
		for i, b := range boxes {
			if b.Checked {
				states = append(states, categories[i].state)
			}
		}
		paths := w.ratings.Select(w.session.Paths, states...)
		if len(paths) == 0 {
			dialog.ShowInformation("Exportar", "Escolha ao menos uma classificação.", w)
			return
		}
		dialog.NewFolderOpen(func(dir fyne.ListableURI, err error) {
			if err != nil {
				dialog.ShowError(err, w)
				return
			}
			if dir != nil {
				w.copyFiles(paths, dir.Path())
			}
		}, w).Show()
	}, w).Show()
}

func (w *Window) copyFiles(paths []string, dst string) {

	ctx, cancel := context.WithCancel(context.Background())
	w.cancelExport = cancel
	w.SetCloseIntercept(func() {
		dialog.NewConfirm("Exportação em andamento", "Cancelar as cópias restantes e fechar o AstroLens?", func(ok bool) {
			if ok {
				cancel()
				w.closeAfterExport = true
				if !w.exporting {
					w.Close()
				}
			}
		}, w).Show()
	})
	w.exporting = true
	w.export.Disable()
	bar := widget.NewProgressBar()
	bar.Max = float64(len(paths))
	bar.TextFormatter = func() string { return fmt.Sprintf("%.0f / %d", bar.Value, len(paths)) }
	progress := dialog.NewCustom("Copiando originais", "Cancelar", container.NewVBox(widget.NewLabel(filepath.Base(dst)), bar), w)
	progress.SetOnClosed(cancel)
	progress.Show()
	dispatch := w.dispatch
	go func() {
		result := viewer.Export(ctx, paths, dst, func(n int) {
			dispatch(func() {
				if !w.closed {
					bar.SetValue(float64(n))
				}
			})
		})
		dispatch(func() {
			if w.closed {
				return
			}
			w.exporting = false
			w.SetCloseIntercept(nil)
			if w.closeAfterExport {
				w.Close()
				return
			}
			w.updateMark()
			title := "Exportação concluída"
			if ctx.Err() != nil {
				title = "Exportação cancelada"
			} else if len(result.Errors) > 0 {
				title = "Exportação com falhas"
			}
			progress.Hide()
			cancel()
			msg := fmt.Sprintf("%s\n\nCopiados: %d de %d\nJá existentes: %d\nFalhas: %d", dst, result.Copied, len(paths), result.Skipped, len(result.Errors))
			if len(result.Errors) > 0 {
				msg += "\n" + strings.Join(result.Errors[:min(3, len(result.Errors))], "\n")
			}
			dialog.ShowInformation(title, msg, w)
		})
	}()
}

func (w *Window) confirmApproval() {

	if len(w.rows) == 0 {
		return
	}
	w.stopPlay()
	all := w.session.Paths
	visible := make([]string, 0, len(w.visible))
	for _, i := range w.visible {
		visible = append(visible, all[i])
	}

	suspects := map[string]bool{}
	for i, r := range w.rows {
		if r.quality.Trailed {
			suspects[all[i]] = true
		}
	}
	scopePaths := all
	var selected []string
	include := widget.NewCheck("Incluir possíveis rastros", nil)
	summary := widget.NewLabel("")
	update := func() {
		selected = nil
		for _, path := range scopePaths {
			if include.Checked || !suspects[path] {
				selected = append(selected, path)
			}
		}
		changed := len(selected) - len(w.ratings.Select(selected, viewer.Approved))
		rejected := len(w.ratings.Select(selected, viewer.Rejected))
		favorites := len(w.ratings.Select(selected, viewer.Favorite))
		summary.SetText(fmt.Sprintf("Exposições selecionadas: %d   ·   Alterações: %d\nRejeitadas que passarão a aprovadas: %d\nFavoritas que passarão a aprovadas: %d", len(selected), changed, rejected, favorites))
	}
	content := container.NewVBox()
	if len(visible) > 0 && len(visible) < len(all) {
		scope := widget.NewRadioGroup([]string{"Somente o filtro atual", "Sessão inteira"}, nil)
		scope.Required = true
		scope.OnChanged = func(option string) {
			scopePaths = all
			if option == scope.Options[0] {
				scopePaths = visible
			}
			update()
		}
		scope.SetSelected(scope.Options[0])
		content.Add(scope)
	} else {
		content.Add(widget.NewLabel("Sessão inteira"))
	}
	if len(suspects) > 0 {
		include.OnChanged = func(bool) { update() }
		content.Add(include)
	}
	if !w.ready {
		content.Add(widget.NewLabel("Análise incompleta. Ainda pode haver rastros sem identificação."))
	}
	update()
	content.Add(summary)
	dialog.NewCustomConfirm("Aprovar todas as exposições?", "Aprovar", "Cancelar", content, func(ok bool) {
		if !ok || !slices.Equal(w.session.Paths, all) {
			return
		}
		if len(selected) == 0 {
			dialog.ShowInformation("Aprovação", "Nenhuma exposição selecionada.", w)
			return
		}
		if err := w.ratings.SetMany(selected, viewer.Approved); err != nil {
			dialog.ShowError(err, w)
			return
		}
		w.Canvas().Unfocus()
		w.refilter()
	}, w).Show()
}
