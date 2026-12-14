package ui

import (
	"fmt"
	"path/filepath"
	"slices"
	"strconv"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/dialog"
	"fyne.io/fyne/v2/widget"

	"github.com/helderfaris/astrolens/internal/imaging"
)

const (
	allWidths = "Qualquer FWHM"
	broad     = "Acima do limite"
	narrow    = "Dentro do limite"
	unknown   = "Sem medição"
	trails    = "Possível rastro"
)

type focusReview struct {
	mode                         *widget.Select
	configure, measurements      *widget.Button
	caption                      *widget.Label
	pixels                       bool
	scale, manual, center, limit float64
	ready                        bool
}

func number(s string) float64 {
	n, err := strconv.ParseFloat(strings.ReplaceAll(strings.TrimSpace(s), ",", "."), 64)
	if err != nil || !imaging.Valid(n) || n <= 0 {
		return 0
	}
	return n
}

func (r exposure) plateScale() float64 {
	return imaging.SubframeScale(r.pitch, r.focal)
}

func (a *focusReview) unit() string {
	if a.pixels {
		return "px"
	}
	return "″"
}

func (a *focusReview) value(r exposure) float64 {

	if r.failed || r.quality.Stars == 0 || !imaging.Valid(r.quality.FWHM) || r.quality.FWHM <= 0 {
		return 0
	}
	if a.pixels {
		return r.quality.FWHM
	}
	scale := a.scale
	if scale == 0 {
		scale = r.plateScale()
	}

	return scale * r.quality.FWHM
}

func (a *focusReview) status(r exposure) string {

	if r.failed {
		return "Erro de leitura"
	}
	if r.quality.Trailed {
		return trails
	}
	if r.quality.Stars == 0 {
		return unknown
	}
	v := a.value(r)
	if v <= 0 {
		return "Sem escala"
	}
	if a.limit <= 0 {
		return "Sem limite"
	}
	if v > a.limit {
		return broad
	}
	return narrow
}

func (a *focusReview) matches(r exposure) bool {

	switch a.mode.Selected {
	case unknown:
		return a.value(r) == 0
	case broad:
		return a.limit > 0 && a.value(r) > a.limit
	case narrow, trails:
		return a.status(r) == a.mode.Selected
	}
	return true
}

func (a *focusReview) format(v float64) string {
	if v <= 0 {
		return "—"
	}
	return fmt.Sprintf("%.2f %s", v, a.unit())
}

func (w *Window) focusControls() fyne.CanvasObject {

	a := &w.focusReview
	a.mode = &widget.Select{Options: []string{allWidths, broad, narrow, trails, unknown}, Selected: allWidths, PlaceHolder: "FWHM", OnChanged: func(string) {
		if len(w.rows) > 0 {
			w.stopPlay()
			w.Canvas().Unfocus()
			w.refilter()
		}
	}}
	a.mode.ExtendBaseWidget(a.mode)
	a.mode.Disable()
	a.caption = widget.NewLabel("")
	a.caption.Truncation = fyne.TextTruncateEllipsis
	a.configure = widget.NewButton("Limite", w.focusDialog)
	a.measurements = widget.NewButton("Medições", w.measurementTable)
	a.configure.Disable()
	a.measurements.Disable()

	return a.mode
}

func (w *Window) resetFocus() {

	a := &w.focusReview
	a.ready = false
	a.pixels = false
	a.manual, a.scale, a.center, a.limit = 0, 0, 0, 0
	a.mode.SetSelected(allWidths)
	a.mode.Disable()
	a.configure.Disable()
	a.measurements.Disable()
	a.caption.SetText("")
}

// Compute against the entire session, never against an already filtered subset.
func (w *Window) calculateFocus() {

	a := &w.focusReview
	if !a.ready {
		hasScale := false
		for _, r := range w.rows {
			if r.thumb == nil && !r.failed {
				return
			}
			hasScale = hasScale || r.plateScale() > 0
		}
		a.pixels = !hasScale
		a.ready = true
	}
	values := make([]float64, len(w.rows))
	for i, r := range w.rows {
		values[i] = a.value(r)
	}
	a.center, a.limit = imaging.FWHMLimit(values)
	if a.manual > 0 {
		a.limit = a.manual
	}
	count, missing := 0, 0
	for _, v := range values {
		if v <= 0 {
			missing++
		} else if a.limit > 0 && v > a.limit {
			count++
		}
	}
	summary := fmt.Sprintf("Limite %s   ·   %d acima   ·   %d sem valor", a.format(a.limit), count, missing)
	if a.limit == 0 {
		summary = "Defina um limite de FWHM"
	}
	a.caption.SetText(summary)
	opts := []string{allWidths, broad, narrow, trails, unknown}
	if a.limit == 0 {
		opts = []string{allWidths, trails, unknown}
	}
	a.mode.Options = opts
	a.mode.Enable()
	a.mode.Refresh()
	a.configure.Enable()
	a.measurements.Enable()
	w.list.Refresh()
	if w.frame != nil {
		w.inspect()
	}
}

func (w *Window) focusDialog() {

	w.stopPlay()
	a := &w.focusReview
	units := widget.NewRadioGroup([]string{"Escala FITS por imagem", "Escala fixa (″/px)", "Pixels"}, nil)
	fixed := widget.NewEntry()
	fixed.SetPlaceHolder("Ex. 0,7800")
	pitch, focal := widget.NewEntry(), widget.NewEntry()
	for _, r := range w.rows {
		if r.plateScale() > 0 {
			pitch.SetText(fmt.Sprintf("%.6g", r.pitch))
			focal.SetText(fmt.Sprintf("%.6g", r.focal))
			break
		}
	}
	if i := w.session.Index; i >= 0 && i < len(w.rows) && w.rows[i].plateScale() > 0 {
		pitch.SetText(fmt.Sprintf("%.6g", w.rows[i].pitch))
		focal.SetText(fmt.Sprintf("%.6g", w.rows[i].focal))
	}
	calculate := widget.NewButton("Calcular escala", func() {
		v := imaging.SubframeScale(number(pitch.Text), number(focal.Text))
		if v <= 0 {
			dialog.ShowInformation("Escala", "Informe pixel e distância focal positivos.", w)
			return
		}
		fixed.SetText(strconv.FormatFloat(v, 'f', 8, 64))
		units.SetSelected(units.Options[1])
	})
	units.Required = true
	switch {
	case a.pixels:
		units.SetSelected(units.Options[2])
	case a.scale > 0:
		units.SetSelected(units.Options[1])
		fixed.SetText(strconv.FormatFloat(a.scale, 'f', -1, 64))
	default:
		units.SetSelected(units.Options[0])
	}
	maxWidth := widget.NewEntry()
	maxWidth.SetPlaceHolder("Vazio para limite automático")
	if a.manual > 0 {
		maxWidth.SetText(fmt.Sprint(a.manual))
	}
	preview := widget.NewLabel("")
	update := func() {
		trial := focusReview{pixels: units.Selected == units.Options[2]}
		if units.Selected == units.Options[1] {
			trial.scale = number(fixed.Text)
			if trial.scale == 0 {
				preview.SetText("Informe a escala fixa.")
				return
			}
		}
		var values []float64
		for _, r := range w.rows {
			values = append(values, trial.value(r))
		}
		mid, cut := imaging.FWHMLimit(values)
		preview.SetText("Mediana " + trial.format(mid) + "    ·    Automático " + trial.format(cut))
	}
	units.OnChanged = func(string) { maxWidth.SetText(""); update() }
	fixed.OnChanged = func(string) { update() }
	update()
	content := container.NewVBox(units, widget.NewForm(widget.NewFormItem("Pixel efetivo (µm)", pitch), widget.NewFormItem("Distância focal (mm)", focal)), calculate, fixed, widget.NewSeparator(), preview, widget.NewLabel("FWHM máximo na unidade selecionada"), maxWidth, widget.NewLabel("Auto usa a mediana + 3 desvios robustos (mín. 5 imagens)."))
	var d dialog.Dialog
	apply := widget.NewButton("Aplicar", func() {
		scale, limit := 0., number(maxWidth.Text)
		if units.Selected == units.Options[1] {
			scale = number(fixed.Text)
			if scale <= 0 {
				dialog.ShowInformation("Escala", "Informe uma escala positiva.", w)
				return
			}
		}
		if strings.TrimSpace(maxWidth.Text) != "" && limit == 0 {
			dialog.ShowInformation("Limite", "Use um número positivo ou deixe vazio.", w)
			return
		}
		a.manual, a.scale, a.pixels = limit, scale, units.Selected == units.Options[2]
		d.Hide()
		w.calculateFocus()
		if a.limit == 0 {
			a.mode.SetSelected(allWidths)
		}
		w.refilter()
	})
	apply.Importance = widget.HighImportance
	content.Add(apply)
	d = dialog.NewCustom("Escala e limite de FWHM", "Cancelar", content, w)
	d.Show()
}

func (w *Window) measurementTable() {

	w.stopPlay()
	a := &w.focusReview
	indices := make([]int, len(w.rows))
	for i := range indices {
		indices[i] = i
	}
	var d dialog.Dialog
	list := widget.NewList(func() int { return len(indices) }, func() fyne.CanvasObject {
		name := widget.NewLabel("")
		name.Truncation = fyne.TextTruncateEllipsis
		data := widget.NewLabelWithStyle("", fyne.TextAlignLeading, fyne.TextStyle{Monospace: true})
		return container.NewBorder(nil, nil, container.NewGridWrap(fyne.NewSize(445, 36), data), nil, name)
	}, func(pos int, obj fyne.CanvasObject) {
		i := indices[pos]
		r := w.rows[i]
		parts := obj.(*fyne.Container).Objects
		parts[0].(*widget.Label).SetText(filepath.Base(w.session.Paths[i]))
		parts[1].(*fyne.Container).Objects[0].(*widget.Label).SetText(fmt.Sprintf("%03d  %9s  %5d   %-17s", i+1, a.format(a.value(r)), r.quality.Stars, a.status(r)))
	})
	list.OnSelected = func(pos int) {
		i := indices[pos]
		d.Hide()
		w.filter.SetSelected("Todas")
		a.mode.SetSelected(allWidths)
		w.selectFrame(i)
	}
	sortRows := func(desc bool) {
		slices.SortStableFunc(indices, func(i, j int) int {
			x, y := a.value(w.rows[i]), a.value(w.rows[j])
			if x == y {
				return i - j
			}
			if x == 0 {
				return 1
			}
			if y == 0 {
				return -1
			}
			if (x < y) != desc {
				return -1
			}
			return 1
		})
		list.Refresh()
		list.ScrollToTop()
	}
	sortRows(false)
	top := container.NewVBox(container.NewHBox(widget.NewButton("Menor primeiro", func() { sortRows(false) }), widget.NewButton("Maior primeiro", func() { sortRows(true) }), widget.NewLabel("Mediana "+a.format(a.center)+"   ·   Limite "+a.format(a.limit))), widget.NewLabelWithStyle("Nº       FWHM    Estrelas  Avaliação               Arquivo", fyne.TextAlignLeading, fyne.TextStyle{Monospace: true}))
	d = dialog.NewCustom("Medições da sessão · FWHM", "Fechar", container.NewBorder(top, nil, nil, nil, list), w)
	d.Resize(fyne.NewSize(min(1080, w.Canvas().Size().Width-40), min(620, w.Canvas().Size().Height-40)))
	d.Show()
}
