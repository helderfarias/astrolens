package ui

import (
	"context"
	"fmt"
	"fyne.io/fyne/v2/dialog"
	"github.com/helderfaris/astrolens/internal/fits"
	"github.com/helderfaris/astrolens/internal/imaging"
	"github.com/helderfaris/astrolens/internal/viewer"
	"math"
	"os"
	"path/filepath"
	"slices"
)

// Only the UI goroutine replaces jobs. A running decoder can finish, but
// a canceled job must never publish its result to the next exposure.
func (w *Window) submit(work func(context.Context) func()) {

	w.cancel()
	ctx, cancel := context.WithCancel(context.Background())
	w.cancel = cancel
	select {
	case <-w.jobs:
	default:
	}
	w.jobs <- func() {
		publish := work(ctx)
		if ctx.Err() == nil {
			w.dispatch(func() {
				if ctx.Err() == nil {
					publish()
				}
			})
		}
	}
}

func (w *Window) Open(path string) {

	w.stopPlay()
	if w.stopScan != nil {
		w.stopScan()
	}
	w.rows = nil
	w.resetFocus()
	w.visible = nil
	w.filter.SetSelected("Todas")
	w.hist.Show()
	w.updateMark()
	w.list.UnselectAll()
	w.list.Refresh()
	w.updateChart()
	path = filepath.Clean(path)
	w.session = viewer.Session{Paths: []string{path}}
	w.load(path, true)
}

func (w *Window) move(delta int) {

	pos := slices.Index(w.visible, w.session.Index) + delta
	if pos >= 0 && pos < len(w.visible) {
		w.selectFrame(w.visible[pos])
	}
}

func (w *Window) load(path string, browse bool) {

	w.generation++
	w.summary.SetText("—")
	w.metadata.SetText("")
	w.frame = nil
	w.debayer.Disable()
	w.vp.pic.Hide()
	w.pixel.SetText("")
	w.zoom.SetText("")
	w.details.SetText("")
	w.name.SetText(filepath.Base(path))
	w.position.SetText("…")
	w.message.SetText("Carregando…")
	w.message.Show()
	w.hist.Image = histogram(imaging.Stats{})
	w.hist.Refresh()
	w.header()
	if !w.fixed.Checked {
		w.low.SetText("")
		w.high.SetText("")
	}
	session := w.session
	w.submit(func(ctx context.Context) func() {
		if browse {
			if info, e := os.Stat(path); e == nil && info.IsDir() {
				var err error
				session, err = viewer.Folder(path)
				if err != nil {
					return func() { w.message.SetText(err.Error()); w.position.SetText("—") }
				}
				path = session.Paths[0]
			} else {
				session = viewer.Browse(path)
			}
		}
		f, err := fits.Open(path)
		var stats imaging.Stats
		var row exposure
		if err == nil && ctx.Err() == nil {
			stats = imaging.Analyze(f)
			if !imaging.Valid(stats.Min) {
				err = fmt.Errorf("sem pixels válidos")
			}
		}

		if err == nil && ctx.Err() == nil {
			row = preview(ctx, f, stats)
		} else {
			row.failed = true
		}
		return func() {
			w.session = session
			if browse {
				w.rows = make([]exposure, len(session.Paths))
				var reviewErr error
				w.ratings, reviewErr = viewer.ReadReview(w.configDir, filepath.Dir(path))
				if reviewErr != nil {
					dialog.ShowError(reviewErr, w)
				}
				w.scan()
			}
			i := session.Index

			w.rows[i] = row
			if !w.ready {
				w.calculateFocus()
			}
			w.name.SetText(filepath.Base(path))
			w.refilter()
			if w.session.Index != i {
				return
			}
			if err != nil {
				w.message.SetText(err.Error())
				w.schedule()
				return
			}
			if f.W != w.oldW || f.H != w.oldH {
				w.fit = true
			}
			w.oldW, w.oldH = f.W, f.H
			w.frame, w.stats = f, stats
			w.inspect()
			w.header()
			if stats.Color != nil {
				w.debayer.Enable()
			}
			w.refreshHistogram()
			if !w.fixed.Checked || w.levels.High <= w.levels.Low {
				w.setAuto()
			}
			w.syncLevels()
			info := fmt.Sprintf("HDU %d    %d × %d", f.HDU, f.W, f.H)
			for _, key := range []string{"EXPTIME", "FILTER", "BAYERPAT"} {
				if v := f.Keys[key]; v != "" {
					info += "    " + key + " " + v
				}
			}
			w.details.SetText(info)
			w.render()
		}
	})
}

func (w *Window) render() {

	f := w.frame
	width, height := w.vp.w, w.vp.h
	if f == nil || width <= 0 || height <= 0 {
		return
	}
	if w.fit {
		w.view = imaging.Fit(f, width, height)
	}
	v, l := w.view, w.levels
	display := imaging.Display{}
	if c := w.colorStats(); c != nil {
		display.Pattern = imaging.Pattern(f)
		display.Offset = c.Offset
		if w.stretch {
			display.Gain = c.Gain
		}
	}
	if display.Gain == 0 {
		display.Gain = 1
	}
	display.Gain *= math.Exp2(w.brightness.Value / 40)
	span := (l.High - l.Low) * math.Exp2(-w.contrast.Value/50)
	l.High = l.Low + span
	w.zoom.SetText(fmt.Sprintf("%.1f%%", 100*v.Scale))
	w.submit(func(ctx context.Context) func() {
		img := display.Render(ctx, f, v, l, width, height)

		return func() {
			w.message.Hide()
			w.vp.pic.Image = img
			w.vp.pic.Show()
			w.vp.pic.Refresh()
			w.schedule()
		}
	})
}
