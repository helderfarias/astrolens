package imaging

import (
	"math"
	"testing"
)

func TestStellarProfile(t *testing.T) {

	field := func(x, y int) float64 {
		dx, dy := float64(x-40), float64(y-40)
		return 100 + float64((x+y)%3-1) + 500*math.Exp(-(dx*dx+dy*dy)/8)
	}
	q := measure(80, 80, field)
	if q.Stars != 1 || math.Abs(q.FWHM-4.71) > .4 || q.Ecc > .1 || q.SNR < 100 {
		t.Fatal(q)
	}
	if flat := measure(80, 80, func(int, int) float64 { return 42 }); flat.Stars != 0 {
		t.Fatal(flat)
	}
}
