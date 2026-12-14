package ui

import (
	"context"
	"fmt"
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/dialog"
	"fyne.io/fyne/v2/storage"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
	"github.com/helderfaris/astrolens/internal/fits"
	"github.com/helderfaris/astrolens/internal/imaging"
	"github.com/helderfaris/astrolens/internal/viewer"
	"strconv"
	"strings"
)

type Window struct {
	review
	brightness, contrast *widget.Slider
	debayer              *widget.Check
	stretch              bool
	black, white         *widget.Slider
	syncing              bool
	fyne.Window
	session                                              viewer.Session
	vp                                                   *viewport
	frame                                                *fits.Frame
	stats                                                imaging.Stats
	view                                                 imaging.View
	levels                                               imaging.Levels
	fit                                                  bool
	oldW, oldH                                           int
	name, position, pixel, details, zoom, cards, message *widget.Label
	low, high, search                                    *widget.Entry
	fixed                                                *widget.Check
	hist                                                 *canvas.Image
	dispatch                                             func(func())
	jobs                                                 chan func()
	cancel                                               context.CancelFunc
}

func New(a fyne.App) *Window {

	w := &Window{dispatch: fyne.Do, Window: a.NewWindow("AstroLens"), fit: true, jobs: make(chan func(), 1), cancel: func() {}}
	go func() {
		for job := range w.jobs {
			job()
		}
	}()
	w.SetOnClosed(func() {
		w.closed = true
		if w.cancelExport != nil {
			w.cancelExport()
		}
		w.stopPlay()
		if w.stopScan != nil {
			w.stopScan()
		}
		w.cancel()
		close(w.jobs)
	})

	w.vp = newViewport(w)
	w.name = widget.NewLabelWithStyle("AstroLens", fyne.TextAlignLeading, fyne.TextStyle{Bold: true})
	w.name.Truncation = fyne.TextTruncateEllipsis
	w.position = widget.NewLabel("—")
	w.position.Alignment = fyne.TextAlignCenter
	w.zoom = widget.NewLabel("")
	w.details = widget.NewLabel("")
	w.pixel = widget.NewLabel("")
	w.message = widget.NewLabel("Abra ou arraste uma imagem FITS")
	w.message.Alignment = fyne.TextAlignCenter
	w.message.Wrapping = fyne.TextWrapWord

	strip := w.filmstrip()
	panel := w.panel()
	compare := w.comparison()
	folder := widget.NewButtonWithIcon("Pasta", theme.FolderOpenIcon(), w.folder)
	folder.Importance = widget.HighImportance
	w.play = widget.NewButton("Reproduzir", w.togglePlay)
	left := container.NewHBox(folder, widget.NewButton("Arquivo", w.choose), widget.NewButtonWithIcon("", theme.NavigateBackIcon(), func() { w.move(-1) }), container.NewGridWrap(fyne.NewSize(86, 36), w.position), widget.NewButtonWithIcon("", theme.NavigateNextIcon(), func() { w.move(1) }), w.play)
	toggle := func(o fyne.CanvasObject) func() {
		return func() {
			if o.Visible() {
				o.Hide()
			} else {
				o.Show()
			}
			w.Content().Refresh()
		}
	}
	right := container.NewHBox(widget.NewButton("Sessão", toggle(strip)), widget.NewButton("Gráfico", toggle(compare)), widget.NewButton("Inspetor", toggle(panel)), widget.NewButtonWithIcon("Sobre", theme.InfoIcon(), w.about))
	top := container.NewBorder(nil, nil, left, right, w.name)
	w.brightness, w.contrast = widget.NewSlider(-100, 100), widget.NewSlider(-100, 100)
	for _, slider := range []*widget.Slider{w.brightness, w.contrast} {
		slider.OnChanged = func(float64) {
			if !w.syncing {
				w.render()
			}
		}
	}
	zoom := container.NewHBox(widget.NewButton("Ajustar", func() { w.fit = true; w.render() }), widget.NewButton("1:1", func() {
		if w.frame != nil {
			w.fit = false
			w.view.Scale = 1
			w.render()
		}
	}), container.NewGridWrap(fyne.NewSize(76, 36), w.zoom))
	adjust := container.NewGridWithColumns(2, container.NewBorder(nil, nil, widget.NewLabel("Brilho"), nil, w.brightness), container.NewBorder(nil, nil, widget.NewLabel("Stretch"), nil, w.contrast))
	controls := container.NewBorder(nil, nil, zoom, nil, adjust)
	w.details.Truncation = fyne.TextTruncateEllipsis
	w.details.Alignment = fyne.TextAlignTrailing
	status := container.NewBorder(nil, nil, container.NewGridWrap(fyne.NewSize(245, 36), w.pixel), nil, w.details)
	center := container.NewBorder(nil, container.NewVBox(controls, status, widget.NewSeparator(), compare), nil, nil, container.NewStack(w.vp, w.message))
	w.SetContent(container.NewBorder(container.NewVBox(top, widget.NewSeparator()), nil, strip, panel, center))
	w.Resize(fyne.NewSize(1360, 850))
	w.Canvas().SetOnTypedKey(func(e *fyne.KeyEvent) {
		if _, typing := w.Canvas().Focused().(*widget.Entry); typing || w.Canvas().Overlays().Top() != nil {
			return
		}
		for _, c := range categories {
			if e.Name == c.key {
				w.rate(c.state)
				return
			}
		}
		switch e.Name {
		case fyne.KeyLeft, fyne.KeyUp:
			w.move(-1)
		case fyne.KeyRight, fyne.KeyDown:
			w.move(1)
		}
	})
	w.SetOnDropped(func(_ fyne.Position, items []fyne.URI) {
		if len(items) > 0 {
			w.Open(items[0].Path())
		}
	})

	return w
}

func (w *Window) choose() {

	d := dialog.NewFileOpen(func(r fyne.URIReadCloser, err error) {
		if err != nil {
			dialog.ShowError(err, w)
			return
		}
		if r == nil {
			return
		}
		path := r.URI().Path()
		r.Close()
		w.Open(path)
	}, w)
	d.SetFilter(storage.NewExtensionFileFilter([]string{".fit", ".fits", ".fts"}))
	d.Show()
}

func (w *Window) panel() fyne.CanvasObject {

	w.hist = canvas.NewImageFromImage(histogram(imaging.Stats{}))
	w.hist.SetMinSize(fyne.NewSize(256, 96))
	w.debayer = widget.NewCheck("Cor · Debayer", func(bool) {
		if w.frame != nil {
			w.refreshHistogram()
			w.auto()
		}
	})
	w.debayer.SetChecked(true)
	w.debayer.Disable()
	w.black, w.white = widget.NewSlider(0, 1000), widget.NewSlider(0, 1000)
	w.black.OnChanged = func(n float64) { w.slide(n, true) }
	w.white.OnChanged = func(n float64) { w.slide(n, false) }
	w.low, w.high = widget.NewEntry(), widget.NewEntry()
	w.fixed = widget.NewCheck("Fixar níveis", func(b bool) {
		if !b {
			w.auto()
		}
	})
	apply := widget.NewButton("Aplicar", w.apply)
	auto := widget.NewButton("Auto", w.auto)
	auto.Importance = widget.HighImportance
	reset := widget.NewButton("Reset", func() {
		if w.frame == nil {
			return
		}
		w.resetTone()
		w.stretch = false
		w.levels = imaging.Levels{Low: w.stats.Min, High: w.stats.Max}
		if c := w.colorStats(); c != nil {
			w.levels = imaging.Levels{Low: c.Min, High: c.Max}
		}
		w.syncLevels()
		w.render()
	})
	w.low.OnSubmitted = func(string) { w.apply() }
	w.high.OnSubmitted = w.low.OnSubmitted
	levels := container.NewVBox(container.NewBorder(nil, nil, widget.NewLabel("Preto"), nil, w.low), w.black, container.NewBorder(nil, nil, widget.NewLabel("Branco"), nil, w.high), w.white, apply, w.fixed)
	w.search = widget.NewEntry()
	w.search.SetPlaceHolder("Buscar chave")
	w.cards = widget.NewLabelWithStyle("", fyne.TextAlignLeading, fyne.TextStyle{Monospace: true})
	w.search.OnChanged = func(string) { w.header() }
	header := container.NewBorder(w.search, nil, nil, nil, container.NewScroll(w.cards))

	w.summary = widget.NewLabelWithStyle("—", fyne.TextAlignLeading, fyne.TextStyle{Monospace: true})
	w.metadata = widget.NewLabelWithStyle("", fyne.TextAlignLeading, fyne.TextStyle{Monospace: true})
	w.metadata.Truncation = fyne.TextTruncateEllipsis
	title := func(s string) *widget.Label {
		return widget.NewLabelWithStyle(s, fyne.TextAlignLeading, fyne.TextStyle{Bold: true})
	}
	overview := container.NewVBox(title("Histograma"), w.hist, w.debayer, container.NewGridWithColumns(2, auto, reset), widget.NewSeparator(), title("Qualidade · centro"), container.NewGridWrap(fyne.NewSize(256, 128), w.summary), widget.NewSeparator(), title("Dados FITS"), container.NewGridWrap(fyne.NewSize(256, 172), w.metadata))

	tabs := container.NewAppTabs(container.NewTabItem("Visão", container.NewVScroll(overview)), container.NewTabItem("Níveis", container.NewVScroll(levels)), container.NewTabItem("FITS", header))
	return container.NewBorder(nil, nil, nil, nil, tabs)
}

func (w *Window) header() {

	var lines []string
	if w.frame != nil {
		for _, c := range w.frame.Cards {
			if strings.Contains(strings.ToUpper(c[:min(len(c), 8)]), strings.ToUpper(w.search.Text)) {
				lines = append(lines, c)
			}
		}
	}
	w.cards.SetText(strings.Join(lines, "\n"))
}

func (w *Window) apply() {

	if w.frame == nil {
		return
	}
	a, e1 := strconv.ParseFloat(w.low.Text, 64)
	b, e2 := strconv.ParseFloat(w.high.Text, 64)
	if e1 != nil || e2 != nil || !imaging.Valid(a) || !imaging.Valid(b) || a >= b {
		dialog.ShowInformation("Níveis inválidos", "Preto deve ser menor que branco. Use ponto decimal.", w)
		return
	}
	w.levels = imaging.Levels{Low: a, High: b}
	w.syncLevels()
	w.render()
}

func (w *Window) auto() {

	if w.frame == nil {
		return
	}
	w.resetTone()
	w.setAuto()
	w.syncLevels()
	w.render()
}

func (w *Window) syncLevels() {
	w.syncing = true
	defer func() { w.syncing = false }()
	lo, hi := w.rangeLimits()
	if hi > lo {
		w.black.SetValue(1000 * (w.levels.Low - lo) / (hi - lo))
		w.white.SetValue(1000 * (w.levels.High - lo) / (hi - lo))
	}
	w.low.SetText(fmt.Sprint(w.levels.Low))
	w.high.SetText(fmt.Sprint(w.levels.High))
}

func (w *Window) resetTone() {
	w.syncing = true
	w.brightness.SetValue(0)
	w.contrast.SetValue(0)
	w.syncing = false
}
