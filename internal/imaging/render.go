package imaging

import (
	"github.com/helderfaris/astrolens/internal/fits"
	"math"
	"slices"
)

type Levels struct{ Low, High float64 }
type Stats struct {
	Color    *ColorStats
	Auto     Levels
	Min, Max float64
	Bins     [128]int
}

func Valid(v float64) bool {
	return !math.IsNaN(v) && !math.IsInf(v, 0)
}

func Analyze(f *fits.Frame) Stats {

	values := make([]float64, 0, 250000)
	step := max(1, f.W*f.H/250000)
	for i := 0; i < f.W*f.H; i += step {
		if v := f.At(i%f.W, i/f.W); Valid(v) {
			values = append(values, v)
		}
	}
	if len(values) == 0 && step > 1 {
		for i := 0; i < f.W*f.H && len(values) < 250000; i++ {
			if v := f.At(i%f.W, i/f.W); Valid(v) {
				values = append(values, v)
			}
		}
	}
	if len(values) == 0 {
		return Stats{Min: math.NaN()}
	}

	slices.Sort(values)
	n := len(values)
	s := Stats{Min: values[0], Max: values[n-1], Auto: Levels{values[n/200], values[n*999/1000]}}
	if s.Auto.Low == s.Auto.High {
		s.Auto = Levels{s.Min, s.Max}
	}
	for _, v := range values {
		i := 64
		if s.Max > s.Min {
			i = int(127 * ((v - s.Min) / (s.Max - s.Min)))
		}
		s.Bins[max(0, min(i, 127))]++
	}

	s.Color = analyzeColor(f)
	return s
}

type View struct{ X, Y, Scale float64 }

func Fit(f *fits.Frame, w, h int) View {
	return View{float64(f.W) / 2, float64(f.H) / 2, min(float64(w)/float64(f.W), float64(h)/float64(f.H))}
}

func (v View) Pixel(x, y float64, w, h int) (int, int) {
	return int(math.Floor(v.X + (x-float64(w)/2)/v.Scale)), int(math.Ceil(v.Y-(y-float64(h)/2)/v.Scale)) - 1
}

func (v *View) Zoom(x, y, scale float64) {

	delta := 1/v.Scale - 1/scale
	v.X += x * delta
	v.Y -= y * delta
	v.Scale = scale
}
