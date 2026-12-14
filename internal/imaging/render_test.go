package imaging

import (
	"github.com/astrogo/fitsio"
	"github.com/helderfaris/astrolens/internal/fits"
	"image/png"
	"os"
	"path/filepath"
	"testing"
)

func TestOrientation(t *testing.T) {

	path := filepath.Join(t.TempDir(), "a.fits")
	out, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	file, err := fitsio.Create(out)
	if err != nil {
		t.Fatal(err)
	}
	img := fitsio.NewImage(8, []int{3, 2})
	if err = img.Write([]byte{1, 2, 3, 4, 5, 6}); err != nil {
		t.Fatal(err)
	}
	if err = file.Write(img); err != nil {
		t.Fatal(err)
	}
	file.Close()
	out.Close()

	f, err := fits.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	s := Analyze(f)
	pic := Render(t.Context(), f, Fit(f, 3, 2), s.Auto, 3, 2)
	for i, value := range []byte{153, 204, 255, 0, 51, 102} {
		if got := pic.Pix[i*4]; got != value {
			t.Fatalf("%d: %d", i, got)
		}
	}
}

func TestBayerPreview(t *testing.T) {

	path := filepath.Join(t.TempDir(), "color.fit")
	out, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	file, err := fitsio.Create(out)
	if err != nil {
		t.Fatal(err)
	}
	img := fitsio.NewImage(8, []int{4, 4})
	img.Header().Set("BAYERPAT", "RGGB", "")
	if err = img.Write([]byte{220, 100, 220, 100, 100, 30, 100, 30, 220, 100, 220, 100, 100, 30, 100, 30}); err != nil {
		t.Fatal(err)
	}
	if err = file.Write(img); err != nil {
		t.Fatal(err)
	}
	file.Close()
	out.Close()
	f, err := fits.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	for pattern, want := range map[string][3]byte{"RGGB": {220, 100, 30}, "BGGR": {30, 100, 220}} {
		f.Keys["BAYERPAT"] = pattern
		pic := Render(t.Context(), f, Fit(f, 4, 4), Levels{0, 255}, 4, 4)
		for i := 0; i < 16; i++ {
			p := pic.Pix[i*4:]
			if [3]byte(p[:3]) != want {
				t.Fatalf("%s pixel %d: %v", pattern, i, p[:3])
			}
		}
	}
	if f.At(0, 0) != 220 {
		t.Fatal("original altered")
	}
}

func TestLocalColor(t *testing.T) {

	path := os.Getenv("ASTROLENS_COLOR_SAMPLE")
	if path == "" {
		t.Skip("optional local Bayer image")
	}
	f, err := fits.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	stats := Analyze(f).Color
	if stats == nil {
		t.Fatal("no Bayer data")
	}
	d := Display{Pattern: Pattern(f), Offset: stats.Offset, Gain: stats.Gain}
	img := d.Render(t.Context(), f, Fit(f, 800, 545), stats.Auto, 800, 545)
	n := 0
	for i := 0; i < len(img.Pix); i += 4 {
		if img.Pix[i] != img.Pix[i+1] || img.Pix[i] != img.Pix[i+2] {
			n++
		}
	}
	t.Logf("%s levels %v background %v chromatic pixels %d", f.Keys["BAYERPAT"], stats.Auto, stats.Offset, n)
	if n == 0 {
		t.Fatal("monochrome preview")
	}
	if dir := os.Getenv("ASTROLENS_TEST_PREVIEW"); dir != "" {
		out, err := os.CreateTemp(dir, "astrolens-*.png")
		if err != nil {
			t.Fatal(err)
		}
		defer out.Close()
		if err = png.Encode(out, img); err != nil {
			t.Fatal(err)
		}
		t.Log(out.Name())
	}
}
