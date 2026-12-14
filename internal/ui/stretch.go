package ui

import (
	"image"
	"math"

	"github.com/helderfaris/astrolens/internal/imaging"
)

func (w *Window) colorStats() *imaging.ColorStats {
	if !w.debayer.Checked {
		return nil
	}
	return w.stats.Color
}

func (w *Window) setAuto() {

	w.stretch = false
	w.levels = w.stats.Auto
	if c := w.colorStats(); c != nil {
		w.levels = c.Auto
		w.stretch = true
	}
}

func (w *Window) rangeLimits() (float64, float64) {

	a := w.stats.Auto
	if c := w.colorStats(); c != nil {
		a = c.Auto
	}
	span := a.High - a.Low

	return a.Low - span*.15, a.High + span*.5
}

func (w *Window) slide(n float64, black bool) {

	if w.syncing || w.frame == nil {
		return
	}
	lo, hi := w.rangeLimits()
	if hi <= lo {
		return
	}
	value := lo + n*(hi-lo)/1000
	if black {
		w.levels.Low = min(value, w.levels.High-(hi-lo)/1000)
	} else {
		w.levels.High = max(value, w.levels.Low+(hi-lo)/1000)
	}
	w.syncLevels()
	w.render()
}

func (w *Window) refreshHistogram() {

	c := w.colorStats()
	if c == nil {
		w.hist.Image = histogram(w.stats)
	} else {
		img := image.NewRGBA(image.Rect(0, 0, 256, 96))
		for channel, bins := range c.Bins {
			peak := 1
			for _, n := range bins {
				peak = max(peak, n)
			}
			for i, n := range bins {
				height := int(95 * math.Log1p(float64(n)) / math.Log1p(float64(peak)))
				for y := 96 - height; y < 96; y++ {
					for x := 2 * i; x < 2*i+2; x++ {
						p := img.Pix[y*img.Stride+x*4:]
						p[channel] = 190
						if y == 96-height {
							p[channel] = 255
						}
						p[3] = 255
					}
				}
			}
		}
		w.hist.Image = img
	}
	w.hist.Refresh()
}
