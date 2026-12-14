package imaging

import (
	"math"
	"slices"
)

// SubframeScale uses the effective pixel pitch of the stored image.
func SubframeScale(microns, mm float64) float64 {

	scale := microns / mm * 206.265
	if microns <= 0 || mm <= 0 || !Valid(scale) {
		return 0
	}

	return scale
}

// FWHMLimit returns zero for an unavailable cutoff. Never include failed fits.
func FWHMLimit(values []float64) (float64, float64) {

	sample := make([]float64, 0, len(values))
	for _, v := range values {
		if Valid(v) && v > 0 {
			sample = append(sample, v)
		}
	}
	n := len(sample)
	if n == 0 {
		return 0, 0
	}

	mid := func() float64 {
		slices.Sort(sample)
		return (sample[(n-1)/2] + sample[n/2]) / 2
	}
	center := mid()
	if n < 5 {
		return center, 0
	}
	for i, v := range sample {
		sample[i] = math.Abs(v - center)
	}
	mad := mid()
	if mad == 0 {
		return center, center * 1.2
	}

	return center, center + 3*1.4826*mad
}
