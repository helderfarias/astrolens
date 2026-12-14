package ui

import (
	"testing"

	"fyne.io/fyne/v2/test"
	"github.com/helderfaris/fitsview/internal/imaging"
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
