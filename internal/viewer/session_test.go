package viewer

import (
	"os"
	"path/filepath"
	"testing"
)

func TestMove(t *testing.T) {

	dir := t.TempDir()
	for _, name := range []string{"M10.FIT", "M2.fits", "M11.fts", "M3.jpg"} {
		if err := os.WriteFile(filepath.Join(dir, name), nil, 0600); err != nil {
			t.Fatal(err)
		}
	}
	s := Browse(filepath.Join(dir, "M2.fits"))
	if s.Move(-1) != "" || filepath.Base(s.Move(1)) != "M10.FIT" || filepath.Base(s.Move(1)) != "M11.fts" || s.Move(1) != "" {
		t.Fatal(s)
	}
}
