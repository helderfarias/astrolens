package ui

import (
	"image"
	"testing"

	"fyne.io/fyne/v2/test"
	"github.com/helderfaris/astrolens/internal/imaging"
)

func TestFocusCutoff(t *testing.T) {

	app := test.NewApp()
	defer app.Quit()
	w := New(app)
	defer w.Close()

	row := exposure{pitch: 4.63, focal: 1218, quality: imaging.Quality{FWHM: 5, Stars: 12}}
	a := &w.focusReview
	a.limit = 3.8
	if a.status(row) != broad {
		t.Fatal(a.value(row))
	}
	a.mode.SetSelected(broad)
	if !a.matches(row) {
		t.Fatal("should require review")
	}
	a.scale = .75
	if a.matches(row) || a.value(row) != 3.75 {
		t.Fatal("manual scale ignored")
	}
	a.limit = 3.75
	if a.status(row) != narrow {
		t.Fatal("equality should pass")
	}
	a.pixels = true
	if !a.matches(row) || a.value(row) != 5 {
		t.Fatal("pixel mode")
	}
	row.quality.Stars = 0
	if a.matches(row) {
		t.Fatal("no stars considered broad")
	}
	a.mode.SetSelected(unknown)
	if !a.matches(row) {
		t.Fatal("missing measurement")
	}
	w.focusDialog()
}

func TestTrailOverridesAcceptableWidth(t *testing.T) {

	app := test.NewApp()
	defer app.Quit()
	w := New(app)
	defer w.Close()
	w.limit = 5
	w.pixels = true
	r := exposure{quality: imaging.Quality{Trailed: true, Stars: 4, FWHM: 4.57}}
	w.mode.SetSelected(narrow)
	if w.matches(r) || w.status(r) != trails {
		t.Fatal("trailed frame accepted")
	}
	w.mode.SetSelected(trails)
	if !w.matches(r) {
		t.Fatal("missing trail")
	}
	r.quality.Stars = 0
	if !w.matches(r) {
		t.Fatal("trail hidden without FWHM")
	}
}

func TestTrailBandOnSelectedExposure(t *testing.T) {

	app := test.NewApp()
	defer app.Quit()
	w := New(app)
	defer w.Close()
	w.session.Paths = []string{"sample.fit"}
	w.rows = []exposure{{thumb: image.NewRGBA(image.Rect(0, 0, 1, 1)), quality: imaging.Quality{Trailed: true}}}
	w.visible = []int{0}
	w.updateChart()
	img := w.chart.img.Image.(*image.RGBA)
	if img.RGBAAt(10, 74) != trailPink || img.RGBAAt(10, 79) == trailPink {
		t.Fatal("expected separate warning and selection colors")
	}
	w.rows[0].quality.Trailed = false
	w.updateChart()
	if w.chart.img.Image.(*image.RGBA).RGBAAt(10, 74) == trailPink {
		t.Fatal("stale trail band")
	}
}
