package imaging

import (
	"math"
	"testing"
)

func TestSubframeScaleAndLimit(t *testing.T) {

	scale := SubframeScale(4.63, 1218)
	if math.Abs(scale-.7840779556650246) > 1e-10 {
		t.Fatal(scale)
	}
	if SubframeScale(0, 1218) != 0 || SubframeScale(4.63, 0) != 0 {
		t.Fatal("invalid optics")
	}
	center, limit := FWHMLimit([]float64{0, 3.2, 3.3, 3.4, 3.5, 3.6, 9, math.NaN()})
	if math.Abs(center-3.45) > 1e-8 || limit <= 3.6 || limit >= 9 {
		t.Fatal(center, limit)
	}
	if _, l := FWHMLimit([]float64{3, 4}); l != 0 {
		t.Fatal(l)
	}
}
