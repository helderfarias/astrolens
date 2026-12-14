package fits

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestUnsigned(t *testing.T) {

	var h strings.Builder
	for _, card := range []string{"SIMPLE  =                    T", "BITPIX  =                   16", "NAXIS   =                    2", "NAXIS1  =                    3", "NAXIS2  =                    1", "BZERO   =                32768", "END"} {
		fmt.Fprintf(&h, "%-80s", card)
	}

	path := filepath.Join(t.TempDir(), "a.fit")
	data := append([]byte(fmt.Sprintf("%-2880s", h.String())), make([]byte, 2880)...)
	copy(data[2880:], []byte{128, 0, 0, 0, 127, 255})
	if err := os.WriteFile(path, data, 0600); err != nil {
		t.Fatal(err)
	}

	f, err := Open(path)
	if err != nil {
		t.Fatal(err)
	}

	for i, want := range []float64{0, 32768, 65535} {
		if got := f.At(i, 0); got != want {
			t.Fatalf("%d: %g", i, got)
		}
	}
}

func TestLocalExposure(t *testing.T) {

	path := os.Getenv("ASTROLENS_SAMPLE")
	if path == "" {
		t.Skip("set ASTROLENS_SAMPLE to check a local image")
	}
	f, err := Open(path)
	if err != nil {
		t.Fatal(err)
	}
	t.Logf("%dx%d BITPIX=%d HDU=%d center=%g", f.W, f.H, f.Depth, f.HDU, f.At(f.W/2, f.H/2))
}
