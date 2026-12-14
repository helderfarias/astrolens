package imaging

import (
	"math"
	"slices"

	"github.com/helderfaris/astrolens/internal/fits"
)

type Quality struct {
	Trailed                           bool
	Aligned, Sources                  int
	Stars                             int
	FWHM, Ecc, SNR, Background, Noise float64
}

// Compare identical central regions rather than mixing field curvature and focus.
func Inspect(f *fits.Frame) Quality {

	w, h := min(1024, f.W), min(1024, f.H)
	dx, dy := (f.W-w)/2, (f.H-h)/2
	bayer := Pattern(f) != (Mosaic{})
	return measure(w, h, func(x, y int) float64 {
		x += dx
		y += dy
		if !bayer {
			return f.At(x, y)
		}
		return (f.At(x, y) + f.At(x+1, y) + f.At(x, y+1) + f.At(x+1, y+1)) / 4
	})
}

func median(a []float64) float64 {
	if len(a) == 0 {
		return 0
	}
	slices.Sort(a)
	return a[len(a)/2]
}

func measure(w, h int, at func(int, int) float64) Quality {

	data := make([]float64, w*h)
	var sample []float64
	for i := range data {
		v := at(i%w, i/w)
		data[i] = v
		if i%17 == 0 && Valid(v) {
			sample = append(sample, v)
		}
	}
	q := Quality{Background: median(sample)}
	for i, v := range sample {
		sample[i] = math.Abs(v - q.Background)
	}
	q.Noise = 1.4826 * median(sample)
	q.Aligned, q.Sources = detectTrails(w, h, data)
	q.Trailed = q.Aligned >= 3 && q.Aligned*3 >= q.Sources
	if q.Noise == 0 {
		return q
	}

	var widths, shapes, peaks []float64
	for y := 6; y < h-6; y++ {
	candidate:
		for x := 6; x < w-6; x++ {
			i := y*w + x
			peak := data[i]
			if !Valid(peak) || peak < q.Background+7*q.Noise {
				continue
			}
			for _, off := range []int{-w - 1, -w, -w + 1, -1, 1, w - 1, w, w + 1} {
				if data[i+off] > peak || off < 0 && data[i+off] == peak {
					continue candidate
				}
			}

			// Local sky from the perimeter of the 13x13 window.
			var ring [48]float64
			n := 0
			for j := -6; j <= 6; j++ {
				for k := -6; k <= 6; k++ {
					if j != 6 && j != -6 && k != 6 && k != -6 {
						continue
					}
					a := data[i+j*w+k]
					if !Valid(a) {
						continue candidate
					}
					ring[n] = a
					n++
				}
			}
			sky := median(ring[:])
			if peak-sky < 7*q.Noise {
				continue
			}
			var sum, mx, my, xx, yy, xy float64
			for j := -5; j <= 5; j++ {
				for k := -5; k <= 5; k++ {
					a := data[i+j*w+k] - sky
					if !Valid(a) || a < 2*q.Noise {
						continue
					}
					sum += a
					mx += a * float64(k)
					my += a * float64(j)
					xx += a * float64(k*k)
					yy += a * float64(j*j)
					xy += a * float64(j*k)
				}
			}
			mx /= sum
			my /= sum
			if math.Hypot(mx, my) > 1.5 {
				continue
			}
			xx = xx/sum - mx*mx
			yy = yy/sum - my*my
			xy = xy/sum - mx*my
			delta := math.Hypot(xx-yy, 2*xy)
			major, minor := (xx+yy+delta)/2, (xx+yy-delta)/2
			if minor < .3 || major > 10 {
				continue
			}
			widths = append(widths, 2.35482*math.Sqrt((major+minor)/2))
			shapes = append(shapes, math.Sqrt(1-minor/major))
			peaks = append(peaks, (peak-sky)/q.Noise)
		}
	}
	q.Stars = len(widths)
	q.FWHM, q.Ecc, q.SNR = median(widths), median(shapes), median(peaks)

	return q
}
