package imaging

import "math"

// Trace complete connected sources before the small FWHM window discards them.
// A shared axis distinguishes tracking errors from isolated galaxies and blends.
func detectTrails(w, h int, data []float64) (int, int) {

	const tile = 64
	mask := make([]bool, len(data))
	for top := 0; top < h; top += tile {
		for left := 0; left < w; left += tile {
			right, bottom := min(left+tile, w), min(top+tile, h)
			var samples [256]float64
			n := 0
			for y := top; y < bottom; y += 4 {
				for x := left; x < right; x += 4 {
					v := data[y*w+x]
					if Valid(v) {
						samples[n] = v
						n++
					}
				}
			}
			if n < 16 {
				continue
			}
			sky := median(samples[:n])
			for i := 0; i < n; i++ {
				samples[i] = math.Abs(samples[i] - sky)
			}
			threshold := sky + 4.5*1.4826*median(samples[:n])
			for y := top; y < bottom; y++ {
				for x := left; x < right; x++ {
					i := y*w + x
					mask[i] = Valid(data[i]) && data[i] > threshold
				}
			}
		}
	}

	var votes [36]int
	var queue []int
	sources := 0
	for start, on := range mask {
		if !on {
			continue
		}
		mask[start] = false
		queue = append(queue[:0], start)
		edge := false
		for j := 0; j < len(queue); j++ {
			i := queue[j]
			x, y := i%w, i/w
			if x == 0 || x == w-1 || y == 0 || y == h-1 {
				edge = true
			}
			for b := max(0, y-1); b <= min(h-1, y+1); b++ {
				for a := max(0, x-1); a <= min(w-1, x+1); a++ {
					k := b*w + a
					if mask[k] {
						mask[k] = false
						queue = append(queue, k)
					}
				}
			}
		}
		if edge || len(queue) < 12 || len(queue) > 3000 {
			continue
		}
		var mx, my, xx, yy, xy float64
		for _, i := range queue {
			x, y := float64(i%w), float64(i/w)
			mx += x
			my += y
			xx += x * x
			yy += y * y
			xy += x * y
		}
		n := float64(len(queue))
		mx /= n
		my /= n
		xx = xx/n - mx*mx
		yy = yy/n - my*my
		xy = xy/n - mx*my
		delta := math.Hypot(xx-yy, 2*xy)
		major, minor := (xx+yy+delta)/2, (xx+yy-delta)/2
		if minor < .24 || minor > 30 {
			continue
		}
		sources++
		if major < 4 || major < 2.1*minor {
			continue
		}
		// Doubled angles wrap at 180 degrees. Allow about 15 degrees of scatter.
		bin := int(math.Round(math.Atan2(2*xy, xx-yy)*18/math.Pi)) + 36
		for d := -3; d <= 3; d++ {
			votes[(bin+d)%36]++
		}
	}
	aligned := 0
	for _, n := range votes {
		aligned = max(aligned, n)
	}
	return aligned, sources
}
