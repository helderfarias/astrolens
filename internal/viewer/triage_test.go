package viewer

import (
	"context"
	"os"
	"path/filepath"
	"testing"
)

func TestReviewAndExport(t *testing.T) {

	root, src, dst := t.TempDir(), t.TempDir(), t.TempDir()
	paths := []string{}
	for _, name := range []string{"1.fit", "2.fit", "3.fit", "4.fit"} {
		p := filepath.Join(src, name)
		if err := os.WriteFile(p, []byte(name), 0600); err != nil {
			t.Fatal(err)
		}
		paths = append(paths, p)
	}
	r, err := ReadReview(root, src)
	if err != nil {
		t.Fatal(err)
	}
	for i, state := range []Rating{Approved, Rejected, Favorite, Neutral} {
		if err = r.Set(paths[i], state); err != nil {
			t.Fatal(err)
		}
	}
	saved, err := ReadReview(root, src)
	if err != nil {
		t.Fatal(err)
	}
	selected := saved.Select(paths, Approved, Favorite)
	if len(selected) != 2 || selected[0] != paths[0] || selected[1] != paths[2] {
		t.Fatal(selected)
	}
	if err = os.WriteFile(filepath.Join(dst, "1.fit"), []byte("original"), 0600); err != nil {
		t.Fatal(err)
	}
	report := Export(context.Background(), selected, dst, nil)
	if report.Copied != 1 || report.Skipped != 1 || len(report.Errors) != 0 {
		t.Fatal(report)
	}
	for name, want := range map[string]string{"1.fit": "original", "3.fit": "3.fit"} {
		b, e := os.ReadFile(filepath.Join(dst, name))
		if e != nil || string(b) != want {
			t.Fatal(name, e)
		}
	}
	if err = saved.Set(paths[0], Neutral); err != nil {
		t.Fatal(err)
	}
	again, err := ReadReview(root, src)
	if err != nil || len(again.Select(paths, Neutral)) != 2 {
		t.Fatal(err)
	}
}

func TestExportCancellationAndMissingFile(t *testing.T) {

	src, dst := t.TempDir(), t.TempDir()
	path := filepath.Join(src, "alvo 01.fits")
	if err := os.WriteFile(path, []byte("pixels"), 0600); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithCancel(t.Context())
	defer cancel()
	result := Export(ctx, []string{filepath.Join(src, "missing.fit"), path}, dst, func(int) { cancel() })
	entries, err := os.ReadDir(dst)
	if err != nil || len(entries) != 0 || len(result.Errors) != 1 || result.Copied != 0 {
		t.Fatal(result, err)
	}
	if err = copyExposure(ctx, path, filepath.Join(dst, "partial.fit")); err != context.Canceled {
		t.Fatal(err)
	}
	if entries, err = os.ReadDir(dst); err != nil || len(entries) != 0 {
		t.Fatal(entries, err)
	}
	result = Export(t.Context(), []string{path}, src, nil)
	if result.Skipped != 1 {
		t.Fatal(result)
	}
	if data, err := os.ReadFile(path); err != nil || string(data) != "pixels" {
		t.Fatal(err)
	}
}

func TestApproveBatch(t *testing.T) {

	root, dir := t.TempDir(), t.TempDir()
	r, err := ReadReview(root, dir)
	if err != nil {
		t.Fatal(err)
	}
	paths := []string{"a.fit", "b.fit", "c.fit"}
	if err = r.Set(paths[0], Rejected); err != nil {
		t.Fatal(err)
	}
	if err = r.Set(paths[2], Favorite); err != nil {
		t.Fatal(err)
	}
	if err = r.SetMany(paths[:2], Approved); err != nil {
		t.Fatal(err)
	}
	saved, err := ReadReview(root, dir)
	if err != nil || len(saved.Select(paths, Approved)) != 2 || saved.Get(paths[2]) != Favorite {
		t.Fatal(saved, err)
	}
	if err = r.SetMany(paths, Approved); err != nil {
		t.Fatal(err)
	}
	saved, err = ReadReview(root, dir)
	if err != nil || len(saved.Select(paths, Approved)) != 3 {
		t.Fatal(saved, err)
	}
}
