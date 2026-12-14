package ui

import (
	"strings"
	"testing"

	"fyne.io/fyne/v2/test"
)

func TestAbout(t *testing.T) {

	a := test.NewApp()
	defer a.Quit()
	w := New(a)
	defer w.Close()
	w.Show()

	if !strings.Contains(test.RenderToMarkup(w.Canvas()), "Sobre") {
		t.Fatal("missing About button")
	}
	w.about()
	markup := test.RenderObjectToMarkup(w.Canvas().Overlays().Top())
	for _, s := range []string{"Sobre o AstroLens", "1.0.1", "Helder Guilherme Farias", "Fechar"} {
		if !strings.Contains(markup, s) {
			t.Errorf("missing %q", s)
		}
	}
}
