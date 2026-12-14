package imaging

import (
	"context"
	"image"
	"math"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"sync"

	"github.com/helderfaris/astrolens/internal/fits"
)

type Mosaic [4]int

// Pattern is indexed in file order, before the viewport flips the Y axis.
func Pattern(f *fits.Frame) Mosaic {

	s := strings.ToUpper(strings.TrimSpace(f.Keys["BAYERPAT"]))
	switch s {
	case "RGGB", "BGGR", "GRBG", "GBRG":
	default:
		return Mosaic{}
	}
	dx, _ := strconv.Atoi(f.Keys["XBAYROFF"])
	dy, _ := strconv.Atoi(f.Keys["YBAYROFF"])
	shift := (dx & 1) | ((dy & 1) << 1)
	var m Mosaic
	for i := range m {
		m[i] = strings.IndexByte("RGB", s[i^shift])
	}

	return m
}

// Interpolate green along the cross and the opposite primary on diagonals.
// Ignore invalid neighbors and never interpolate across the image boundary.
func (m Mosaic) sample(f *fits.Frame, x, y int, center float64) [3]float64 {

	var rgb [3]float64
	var count [3]int
	pos := x&1 + 2*(y&1)
	own := m[pos]
	for j := max(0, y-1); j <= min(f.H-1, y+1); j++ {
		for i := max(0, x-1); i <= min(f.W-1, x+1); i++ {
			c := m[i&1+2*(j&1)]
			if c == own {
				continue
			}
			if a := f.At(i, j); Valid(a) {
				rgb[c] += a
				count[c]++
			}
		}
	}
	for c, n := range count {
		if n > 0 {
			rgb[c] /= float64(n)
		} else {
			rgb[c] = center
		}
	}

	return rgb
}

type ColorStats struct {
	Bins     [3][128]int
	Offset   [3]float64
	Auto     Levels
	Min, Max float64
	Gain     float64
}

func analyzeColor(f *fits.Frame) *ColorStats {

	m := Pattern(f)
	if m == (Mosaic{}) || f.W < 2 || f.H < 2 {
		return nil
	}
	var samples [3][]float64
	// Sampling complete cells avoids bias toward a particular Bayer phase.
	stride := 2 * max(1, int(math.Ceil(math.Sqrt(float64(f.W*f.H)/250000))))
	for y := 0; y+1 < f.H; y += stride {
		for x := 0; x+1 < f.W; x += stride {
			for i, c := range m {
				if a := f.At(x+i%2, y+i/2); Valid(a) {
					samples[c] = append(samples[c], a)
				}
			}
		}
	}
	var mid [3]float64
	for c, v := range samples {
		if len(v) == 0 {
			return nil
		}
		slices.Sort(v)
		mid[c] = v[len(v)/2]
	}

	s := &ColorStats{Min: math.Inf(1), Max: math.Inf(-1)}
	low, high := math.Inf(1), math.Inf(-1)
	for c, v := range samples {
		// Remove the background cast only when the channel has measurable variation.
		if v[0] != v[len(v)-1] {
			s.Offset[c] = mid[c] - mid[1]
		}
		d := s.Offset[c]
		s.Min = min(s.Min, v[0]-d)
		s.Max = max(s.Max, v[len(v)-1]-d)
		low = min(low, v[len(v)/200]-d)
		high = max(high, v[len(v)*999/1000]-d)
	}
	if low >= high {
		low, high = s.Min, s.Max
	}
	s.Auto = Levels{low, high}
	// Place the median sky near 20% while keeping both endpoints fixed.
	s.Gain = 1
	if mid[1] > low && mid[1] < high {
		s.Gain = max(.1, min(8, .25*(high-mid[1])/(mid[1]-low)))
	}
	for c, v := range samples {
		for _, a := range v {
			i := 64
			if s.Max > s.Min {
				i = max(0, min(127, int(127*((a-s.Offset[c]-s.Min)/(s.Max-s.Min)))))
			}
			s.Bins[c][i]++
		}
	}

	return s
}

type Display struct {
	Pattern Mosaic
	Offset  [3]float64
	Gain    float64
}

func Render(ctx context.Context, f *fits.Frame, v View, l Levels, w, h int) *image.RGBA {
	return (Display{Pattern: Pattern(f)}).Render(ctx, f, v, l, w, h)
}

func (d Display) Render(ctx context.Context, f *fits.Frame, v View, l Levels, w, h int) *image.RGBA {

	img := image.NewRGBA(image.Rect(0, 0, w, h))
	tone := func(a float64) byte {
		if l.High <= l.Low {
			return 128
		}
		z := max(0, min(1, (a-l.Low)/(l.High-l.Low)))
		if d.Gain > 0 {
			z = d.Gain * z / (1 + (d.Gain-1)*z)
		}
		return byte(255 * z)
	}
	block := 2 * min(4, int(.5/v.Scale))
	workers := min(8, runtime.GOMAXPROCS(0))
	var wg sync.WaitGroup
	for k := 0; k < workers; k++ {
		wg.Go(func() {
			for y := k; y < h; y += workers {
				if ctx.Err() != nil {
					return
				}
				for x := 0; x < w; x++ {
					i, j := v.Pixel(float64(x)+.5, float64(y)+.5, w, h)
					a := f.At(i, j)
					if !Valid(a) {
						continue
					}
					p := img.Pix[(y*w+x)*4:]
					if d.Pattern == (Mosaic{}) {
						b := tone(a)
						p[0], p[1], p[2] = b, b, b
					} else {
						var rgb [3]float64
						if block >= 2 && f.W >= block && f.H >= block {
							rgb = d.Pattern.average(f, i, j, block, a)
						} else {
							rgb = d.Pattern.sample(f, i, j, a)
						}
						for c, value := range rgb {
							p[c] = tone(value - d.Offset[c])
						}
					}
					p[3] = 255
				}
			}
		})
	}
	wg.Wait()
	if ctx.Err() != nil {
		return nil
	}

	return img
}

// Average complete CFA cells when several sensor pixels share a display pixel.
func (m Mosaic) average(f *fits.Frame, x, y, size int, fallback float64) [3]float64 {

	x = max(0, min(f.W-size, x-size/2))
	y = max(0, min(f.H-size, y-size/2))
	var sums [3]float64
	var counts [3]int
	for j := y; j < y+size; j++ {
		for i := x; i < x+size; i++ {
			c := m[(i&1)+2*(j&1)]
			if a := f.At(i, j); Valid(a) {
				sums[c] += a
				counts[c]++
			}
		}
	}
	for c, n := range counts {
		if n > 0 {
			sums[c] /= float64(n)
		} else {
			sums[c] = fallback
		}
	}

	return sums
}
