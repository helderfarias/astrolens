package ui

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/test"
	"fyne.io/fyne/v2/theme"
	"github.com/astrogo/fitsio"
	"github.com/helderfaris/astrolens/internal/viewer"
	"image/png"
	"os"
	"path/filepath"
	"testing"
	"time"
)

func TestWindow(t *testing.T) {

	a := test.NewApp()
	defer a.Quit()
	w := New(a)
	w.configDir = t.TempDir()
	defer w.Close()
	w.Show()
	w.Resize(fyne.NewSize(1152, 720))
	if w.Title() != "AstroLens" || w.name.Text != "AstroLens" {
		t.Fatalf("unexpected branding: %s", w.Title())
	}

	if w.vp.w < 500 || w.vp.h < 300 {
		t.Fatalf("viewport %dx%d", w.vp.w, w.vp.h)
	}
	if !w.message.Visible() {
		t.Fatal("missing open prompt")
	}
}

func TestReplacePendingFrame(t *testing.T) {

	a := test.NewApp()
	defer a.Quit()
	w := New(a)
	w.configDir = t.TempDir()
	defer w.Close()
	w.Show()
	updates := make(chan func(), 8)
	w.dispatch = func(fn func()) { updates <- fn }
	next := func() func() {
		select {
		case fn := <-updates:
			return fn
		case <-time.After(5 * time.Second):
			t.Fatal("timeout waiting for frame")
		}
		return nil
	}

	dir := t.TempDir()
	path := filepath.Join(dir, "2.fit")
	output, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	file, err := fitsio.Create(output)
	if err != nil {
		t.Fatal(err)
	}
	img := fitsio.NewImage(8, []int{2, 2})
	img.Header().Set("BAYERPAT", "RGGB", "")
	if err = img.Write([]byte{1, 2, 3, 4}); err != nil {
		t.Fatal(err)
	}
	if err = file.Write(img); err != nil {
		t.Fatal(err)
	}
	file.Close()
	output.Close()

	w.Open(filepath.Join(dir, "missing.fit"))
	stale := next()
	w.Open(path)
	next()()
	next()()
	stale()
	if w.debayer.Disabled() || !w.debayer.Checked || w.stats.Color == nil {
		t.Fatal("expected automatic color")
	}
	w.debayer.SetChecked(false)
	next()()
	if w.colorStats() != nil {
		t.Fatal("expected raw")
	}
	w.debayer.SetChecked(true)
	next()()
	if w.frame == nil || w.message.Visible() || !w.vp.pic.Visible() || w.frame.At(1, 1) != 4 {
		t.Fatalf("unexpected image state: %s", w.message.Text)
	}
}

func TestGalleryPreview(t *testing.T) {

	path := os.Getenv("ASTROLENS_GALLERY")
	if path == "" {
		t.Skip("local preview")
	}
	a := test.NewApp()
	defer a.Quit()
	a.Settings().SetTheme(theme.DarkTheme())
	w := New(a)
	w.configDir = t.TempDir()
	defer w.Close()
	w.Show()
	w.Resize(fyne.NewSize(1360, 850))
	updates := make(chan func(), 64)
	w.dispatch = func(fn func()) { updates <- fn }
	w.Open(path)
	for w.message.Visible() || len(w.rows) > 0 && w.rows[len(w.rows)-1].thumb == nil && !w.rows[len(w.rows)-1].failed {
		select {
		case fn := <-updates:
			fn()
		case <-time.After(15 * time.Second):
			t.Fatal("loading timeout")
		}
	}
	w.stopScan()
	t.Log(w.vp.Size(), w.summary.Text, w.caption.Text, w.center, len(w.rows))
	if !w.ready {
		t.Fatal("unfinished measurements")
	}
	out, err := os.CreateTemp("/private/tmp", "gallery-*.png")
	if err != nil {
		t.Fatal(err)
	}
	defer out.Close()
	t.Log(out.Name())
	if err = png.Encode(out, w.Canvas().Capture()); err != nil {
		t.Fatal(err)
	}
	w.measurementTable()
	table, err := os.CreateTemp("/private/tmp", "measurements-*.png")
	if err != nil {
		t.Fatal(err)
	}
	defer table.Close()
	t.Log(table.Name())
	if err = png.Encode(table, w.Canvas().Capture()); err != nil {
		t.Fatal(err)
	}
}

func TestReviewNavigation(t *testing.T) {

	a := test.NewApp()
	defer a.Quit()
	w := New(a)
	w.configDir = t.TempDir()
	defer w.Close()
	w.Show()
	updates := make(chan func(), 16)
	w.dispatch = func(fn func()) { updates <- fn }
	dir := t.TempDir()
	for _, name := range []string{"10.fit", "2.fits", "skip.txt"} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte("invalid"), 0600); err != nil {
			t.Fatal(err)
		}
	}
	wait := func() {
		select {
		case fn := <-updates:
			fn()
		case <-time.After(3 * time.Second):
			t.Fatal("missing update")
		}
	}
	w.Open(dir)
	wait()
	wait()
	if w.name.Text != "2.fits" || len(w.rows) != 2 || !w.rows[1].failed {
		t.Fatal(w.session)
	}
	w.Canvas().Focus(w.list)
	w.Canvas().Focused().TypedKey(&fyne.KeyEvent{Name: fyne.KeyDown})
	if w.session.Index != 1 {
		t.Fatal("down did not open next thumbnail")
	}
	wait()
	w.Canvas().OnTypedKey()(&fyne.KeyEvent{Name: fyne.KeyDown})
	if w.session.Index != 1 {
		t.Fatal("wrapped past last image")
	}
	w.Canvas().OnTypedKey()(&fyne.KeyEvent{Name: fyne.KeyUp})
	if w.session.Index != 0 {
		t.Fatal("up did not open previous thumbnail")
	}
	wait()
	w.buttons[3].OnTapped()
	w.chart.Tapped(&fyne.PointEvent{Position: fyne.NewPos(w.chart.Size().Width*.75, 2)})
	wait()
	if w.name.Text != "10.fit" || w.rating(0) != viewer.Favorite || w.rating(1) != viewer.Neutral {
		t.Fatal(w.session)
	}
	w.list.Select(0)
	wait()
	if w.rating(w.session.Index) != viewer.Favorite {
		t.Fatal("lost selection")
	}
	w.filter.SetSelected("Favoritas")
	w.Canvas().OnTypedKey()(&fyne.KeyEvent{Name: fyne.KeyDown})
	if w.session.Index != 0 {
		t.Fatal("left filtered list")
	}
	if len(w.visible) != 1 {
		t.Fatal(w.visible)
	}
	w.Canvas().OnTypedKey()(&fyne.KeyEvent{Name: fyne.KeyA})
	if len(w.visible) != 0 || w.rating(0) != viewer.Approved {
		t.Fatal(w.visible, w.rating(0))
	}
	w.filter.SetSelected("Todas")
	wait()
	w.Open(dir)
	wait()
	wait()
	if w.rating(0) != viewer.Approved {
		t.Fatal("missing persisted rating")
	}
	dst := t.TempDir()
	w.copyFiles(w.ratings.Select(w.session.Paths, viewer.Approved), dst)
	wait()
	wait()
	files, err := os.ReadDir(dst)
	if err != nil || len(files) != 1 || files[0].Name() != "2.fits" || w.exporting {
		t.Fatal(files, err)
	}
}
