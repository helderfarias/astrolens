package imaging

import (
	"math"
	"os"
	"path/filepath"
	"testing"

	"github.com/helderfaris/astrolens/internal/fits"
)

func TestTrackingTrails(t *testing.T) {

	for _, tc := range []struct {
		length int
		angle  float64
		want   bool
	}{
		{0, 0, false}, {8, 0, true}, {24, math.Pi / 4, true}, {38, math.Pi / 2, true},
	} {
		q := measure(256, 256, func(x, y int) float64 {
			dx, dy := float64(x%64-32), float64(y%64-32)
			v := 100 + float64((x*31+y*11)%7-3)
			for k := -tc.length / 2; k <= tc.length/2; k++ {
				a, b := dx-float64(k)*math.Cos(tc.angle), dy-float64(k)*math.Sin(tc.angle)
				v += 1000 * math.Exp(-(a*a+b*b)/4) / float64(tc.length+1)
			}
			return v
		})
		if q.Trailed != tc.want {
			t.Errorf("length %d: %+v", tc.length, q)
		}
	}
}

func TestLocalTrails(t *testing.T) {

	dir := os.Getenv("ASTROLENS_TRAILS")
	if dir == "" {
		t.Skip("optional local exposures")
	}
	files, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	flagged, total := 0, 0
	for _, file := range files {
		if file.IsDir() {
			continue
		}
		f, err := fits.Open(filepath.Join(dir, file.Name()))
		if err != nil {
			continue
		}
		q := Inspect(f)
		total++
		if q.Trailed {
			flagged++
			t.Log(file.Name(), q)
		}
	}
	t.Log("flagged", flagged, "of", total)
}

func TestTrailSample(t *testing.T) {

	path := os.Getenv("ASTROLENS_TRAIL_SAMPLE")
	if path == "" {
		t.Skip("optional known trailed frame")
	}
	f, err := fits.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	q := Inspect(f)
	t.Logf("%+v", q)
	if !q.Trailed {
		t.Fatal("missed trail")
	}
}
