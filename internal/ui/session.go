package ui

import (
	"context"
	"fmt"
	"image"
	"image/color"
	"math"
	"path/filepath"
	"strconv"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/dialog"
	"fyne.io/fyne/v2/widget"
	"github.com/helderfaris/astrolens/internal/fits"
	"github.com/helderfaris/astrolens/internal/imaging"
	"github.com/helderfaris/astrolens/internal/viewer"
	"slices"
)

type exposure struct {
	pitch, focal float64
	thumb        *image.RGBA
	quality      imaging.Quality
	filter       string
	failed       bool
}

type review struct {
	trailLegend *canvas.Text
	focusReview
	triage
	rows                        []exposure
	list                        *thumbnailList
	summary, progress, metadata *widget.Label
	chart                       *timeline
	metric                      *widget.Select
	play                        *widget.Button
	stopScan                    context.CancelFunc
	timer                       *time.Timer
	playing                     bool
	generation                  int
}

func preview(ctx context.Context, f *fits.Frame, s imaging.Stats) exposure {

	d := imaging.Display{}
	levels := s.Auto
	if c := s.Color; c != nil {
		d = imaging.Display{Pattern: imaging.Pattern(f), Offset: c.Offset, Gain: c.Gain}
		levels = c.Auto
	}
	img := d.Render(ctx, f, imaging.Fit(f, 240, 144), levels, 240, 144)
	if ctx.Err() != nil {
		return exposure{}
	}

	return exposure{pitch: number(f.Keys["XPIXSZ"]), focal: number(f.Keys["FOCALLEN"]), thumb: img, quality: imaging.Inspect(f), filter: f.Keys["FILTER"]}
}

func (w *Window) scan() {

	ctx, cancel := context.WithCancel(context.Background())
	w.stopScan = cancel
	paths, start, dispatch := w.session.Paths, w.session.Index, w.dispatch
	go func() {
		for step := 1; step < len(paths); step++ {
			if ctx.Err() != nil {
				return
			}
			i := (start + step) % len(paths)
			row := exposure{failed: true}
			if f, err := fits.Open(paths[i]); err == nil && ctx.Err() == nil {
				stats := imaging.Analyze(f)
				if imaging.Valid(stats.Min) {
					row = preview(ctx, f, stats)
				}
			}
			if ctx.Err() != nil {
				return
			}
			dispatch(func() {
				if ctx.Err() != nil {
					return
				}
				if w.rows[i].thumb == nil {

					w.rows[i] = row
					if !w.ready {
						w.calculateFocus()
					}
					if pos, ok := slices.BinarySearch(w.visible, i); ok {
						w.list.RefreshItem(pos)
					}
					w.updateChart()
				}
			})
		}
	}()
}

func (w *Window) selectFrame(i int) {

	if i < 0 || i >= len(w.rows) || i == w.session.Index {
		return
	}
	w.session.Index = i
	w.load(w.session.Paths[i], false)
}

// The stock list only moves its highlight. Open the exposure immediately.
type thumbnailList struct {
	widget.List
	owner *Window
}

func (l *thumbnailList) TypedKey(e *fyne.KeyEvent) {

	switch e.Name {
	case fyne.KeyUp, fyne.KeyDown, fyne.KeyLeft, fyne.KeyRight:
		l.owner.Canvas().OnTypedKey()(e)
	default:
		l.List.TypedKey(e)
	}
}

func (w *Window) filmstrip() fyne.CanvasObject {

	w.progress = widget.NewLabel("Nenhuma exposição")
	w.progress.TextStyle.Bold = true
	controls := w.triageControls()
	w.list = &thumbnailList{owner: w}
	w.list.Length = func() int { return len(w.visible) }
	w.list.CreateItem = func() fyne.CanvasObject {
		pic := canvas.NewImageFromImage(image.NewRGBA(image.Rect(0, 0, 1, 1)))
		pic.FillMode = canvas.ImageFillContain
		pic.SetMinSize(fyne.NewSize(180, 108))
		name := widget.NewLabel("")
		name.Truncation = fyne.TextTruncateEllipsis
		meta := widget.NewLabel("")
		meta.TextStyle = fyne.TextStyle{Monospace: true}
		meta.Truncation = fyne.TextTruncateEllipsis
		return container.NewVBox(pic, name, meta)
	}
	w.list.UpdateItem = func(i int, obj fyne.CanvasObject) {
		if i >= len(w.visible) {
			return
		}
		i = w.visible[i]
		row := w.rows[i]
		parts := obj.(*fyne.Container).Objects
		pic := parts[0].(*canvas.Image)
		if row.thumb != nil {
			pic.Image = row.thumb
		} else {
			pic.Image = image.NewRGBA(image.Rect(0, 0, 1, 1))
		}
		pic.Refresh()
		prefix := fmt.Sprintf("%03d  ", i+1)
		switch w.rating(i) {
		case viewer.Favorite:
			prefix = "★ " + prefix
		case viewer.Approved:
			prefix = "✓ " + prefix
		case viewer.Rejected:
			prefix = "✕ " + prefix
		}
		parts[1].(*widget.Label).SetText(prefix + filepath.Base(w.session.Paths[i]))
		label := "Analisando…"
		if row.failed {
			label = "Indisponível"
		} else if row.thumb != nil {
			label = fmt.Sprintf("%s  ★ %d", row.filter, row.quality.Stars)
			if row.quality.Stars > 0 {
				label += "  " + w.format(w.value(row))
				if w.status(row) == broad {
					label = "▲ " + label
				}
			}
		}
		if row.quality.Trailed {
			label = "⚠ Possível rastro"
		}
		parts[2].(*widget.Label).SetText(label)
	}
	w.list.ExtendBaseWidget(w.list)
	w.list.OnSelected = func(pos int) {
		if pos >= 0 && pos < len(w.visible) {
			w.Canvas().Unfocus()
			w.selectFrame(w.visible[pos])
		}
	}
	return container.NewBorder(container.NewVBox(w.progress, w.filter, w.focusControls()), controls, nil, nil, w.list)
}

func (w *Window) folder() {
	dialog.NewFolderOpen(func(dir fyne.ListableURI, err error) {
		if err != nil {
			dialog.ShowError(err, w)
			return
		}
		if dir != nil {
			w.Open(dir.Path())
		}
	}, w).Show()
}

func (w *Window) stopPlay() {

	w.playing = false
	w.generation++
	if w.timer != nil {
		w.timer.Stop()
	}
	w.play.SetText("Reproduzir")
}

func (w *Window) schedule() {

	if !w.playing {
		return
	}
	if w.timer != nil {
		w.timer.Stop()
	}
	w.generation++
	gen := w.generation
	w.timer = time.AfterFunc(time.Second, func() {
		fyne.Do(func() {
			if gen != w.generation {
				return
			}
			if slices.Index(w.visible, w.session.Index)+1 >= len(w.visible) {
				w.stopPlay()
				return
			}
			w.move(1)
		})
	})
}

func (w *Window) togglePlay() {

	if w.playing {
		w.stopPlay()
		return
	}
	if len(w.visible) < 2 {
		return
	}
	w.playing = true
	w.play.SetText("Pausar")
	if w.session.Index == w.visible[len(w.visible)-1] {
		w.selectFrame(w.visible[0])
	} else {
		w.schedule()
	}
}

func (w *Window) inspect() {

	q := w.rows[w.session.Index].quality
	text := fmt.Sprintf("Estrelas     %d", q.Stars)
	if q.Stars > 0 {
		text += fmt.Sprintf("\nFWHM         %.2f px\nExcentric.   %.3f\nSNR de pico  %.1f", q.FWHM, q.Ecc, q.SNR)
	}
	r := w.rows[w.session.Index]
	if r.plateScale() > 0 || w.scale > 0 {
		scale := r.plateScale()
		if w.scale > 0 {
			scale = w.scale
		}
		text += fmt.Sprintf("\nEscala       %.4f ″/px", scale)
	}
	if q.Trailed {
		text += fmt.Sprintf("\nRastro? %d/%d alinhadas", q.Aligned, q.Sources)
	} else if w.ready {
		text += "\n" + w.format(w.value(r)) + " · " + w.status(r)
	}
	w.summary.SetText(text)
	info := ""
	for _, k := range []string{"OBJECT", "FILTER", "EXPTIME", "GAIN", "CCD-TEMP", "INSTRUME", "TELESCOP", "DATE-OBS"} {
		if v := w.frame.Keys[k]; v != "" {
			if k == "CCD-TEMP" || k == "EXPTIME" {
				if n, e := strconv.ParseFloat(v, 64); e == nil {
					v = fmt.Sprintf("%.1f", n)
					if k == "CCD-TEMP" {
						v += " °C"
					} else {
						v += " s"
					}
				}
			}
			info += fmt.Sprintf("%-9s %s\n", k, v)
		}
	}
	w.metadata.SetText(info)
}

type timeline struct {
	widget.BaseWidget
	owner *Window
	img   *canvas.Image
}

func (t *timeline) CreateRenderer() fyne.WidgetRenderer {
	return widget.NewSimpleRenderer(t.img)
}

func (t *timeline) Tapped(e *fyne.PointEvent) {
	if t.Size().Width > 0 {
		pos := int(e.Position.X / t.Size().Width * float32(len(t.owner.visible)))
		if pos >= 0 && pos < len(t.owner.visible) {
			t.owner.selectFrame(t.owner.visible[pos])
		}
	}
}

var trailPink = color.RGBA{255, 80, 179, 255}

func (w *Window) comparison() fyne.CanvasObject {

	t := &timeline{owner: w, img: canvas.NewImageFromImage(image.NewRGBA(image.Rect(0, 0, 1, 1)))}
	t.img.SetMinSize(fyne.NewSize(100, 75))
	t.ExtendBaseWidget(t)
	w.chart = t
	w.metric = &widget.Select{Options: []string{"FWHM", "Excentricidade", "SNR", "Estrelas", "Fundo", "Ruído"}, PlaceHolder: "Métrica", OnChanged: func(string) { w.updateChart() }}
	w.metric.ExtendBaseWidget(w.metric)
	w.trailLegend = canvas.NewText("", trailPink)
	w.trailLegend.TextStyle = fyne.TextStyle{Bold: true}
	w.metric.SetSelected("FWHM")

	return container.NewVBox(container.NewBorder(nil, nil, container.NewHBox(w.metric, w.configure, w.measurements), container.NewGridWrap(fyne.NewSize(184, 36), container.NewCenter(w.trailLegend)), w.caption), t)
}

func (w *Window) updateChart() {

	n := len(w.visible)
	suspects := 0
	for _, idx := range w.visible {
		if w.rows[idx].quality.Trailed {
			suspects++
		}
	}
	w.trailLegend.Text = ""
	if suspects > 0 {
		w.trailLegend.Text = fmt.Sprintf("▰  Possíveis rastros · %d", suspects)
	}
	w.trailLegend.Refresh()
	if n == 0 {
		w.progress.SetText("Exposições")
		w.chart.img.Image = image.NewRGBA(image.Rect(0, 0, 1, 1))
		w.chart.img.Refresh()
		return
	}
	values := make([]float64, n)
	peak := 0.
	done := 0
	for i, idx := range w.visible {
		r := w.rows[idx]
		if r.thumb != nil || r.failed {
			done++
		}
		q := r.quality
		switch w.metric.Selected {
		case "FWHM":
			values[i] = w.value(r)
		case "Excentricidade":
			values[i] = q.Ecc
		case "SNR":
			values[i] = q.SNR
		case "Estrelas":
			values[i] = float64(q.Stars)
		case "Fundo":
			values[i] = q.Background
		case "Ruído":
			values[i] = q.Noise
		}
		peak = max(peak, values[i])
	}
	w.progress.SetText(fmt.Sprintf("Sessão   %d / %d", done, n))
	if w.metric.Selected == "FWHM" {
		peak = max(peak, w.limit)
	}
	width := max(800, min(n*20, 2400))
	img := image.NewRGBA(image.Rect(0, 0, width, 80))
	for i, v := range values {
		c := color.RGBA{78, 133, 215, 255}
		idx := w.visible[i]
		switch w.rating(idx) {
		case viewer.Approved:
			c = color.RGBA{65, 188, 118, 255}
		case viewer.Rejected:
			c = color.RGBA{244, 91, 98, 255}
		case viewer.Favorite:
			c = color.RGBA{255, 187, 68, 255}
		}
		if w.metric.Selected == "FWHM" {
			if v == 0 {
				c = color.RGBA{130, 130, 140, 255}
			} else if w.limit > 0 && v > w.limit {
				c = color.RGBA{255, 129, 45, 255}
			}
		}

		if idx == w.session.Index {
			c = color.RGBA{63, 228, 202, 255}
		}
		if w.rows[idx].thumb == nil && !w.rows[idx].failed {
			continue
		}
		h := 11
		if peak > 0 {
			h += int(math.Round(66 * (max(0, v) / peak)))
		}
		a, b := i*width/n, (i+1)*width/n
		for x := a; x < max(a+1, b-max(1, (b-a)/6)); x++ {
			for y := 80 - h; y < 80; y++ {
				img.SetRGBA(x, y, c)
			}
			// Keep the measurement and selection color above a dedicated warning band.
			if w.rows[idx].quality.Trailed {
				for y := 70; y < 79; y++ {
					marker := trailPink
					if y == 70 || y == 78 {
						marker = color.RGBA{40, 10, 35, 255}
					}
					img.SetRGBA(x, y, marker)
				}
			}
		}
	}
	if w.metric.Selected == "FWHM" && w.limit > 0 {
		y := 69 - int(math.Round(66*w.limit/peak))
		for x := 0; x < width; x++ {
			if x%12 < 8 {
				img.SetRGBA(x, y, color.RGBA{255, 190, 99, 255})
			}
		}
	}
	w.chart.img.Image = img
	w.chart.img.Refresh()
}
