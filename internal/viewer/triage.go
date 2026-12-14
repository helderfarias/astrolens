package viewer

import (
	"context"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"maps"
	"os"
	"path/filepath"
	"slices"
)

type Rating string

const (
	Neutral  Rating = ""
	Approved Rating = "approved"
	Rejected Rating = "rejected"
	Favorite Rating = "favorite"
)

type Review struct {
	file    string
	ratings map[string]Rating
}

func ReadReview(root, dir string) (Review, error) {

	full, err := filepath.Abs(dir)
	if err != nil {
		return Review{}, err
	}
	if root == "" {
		return Review{}, errors.New("diretório de preferências indisponível")
	}
	path := filepath.Join(root, fmt.Sprintf("%x.json", sha256.Sum256([]byte(full))))
	r := Review{path, map[string]Rating{}}
	b, err := os.ReadFile(path)
	if errors.Is(err, os.ErrNotExist) {
		return r, nil
	}
	if err != nil {
		return Review{}, err
	}

	if err = json.Unmarshal(b, &r.ratings); err != nil || r.ratings == nil {
		return Review{}, fmt.Errorf("triagem inválida em %s", path)
	}
	return r, nil
}

func (r Review) Get(path string) Rating {
	return r.ratings[filepath.Base(path)]
}

func (r *Review) Set(path string, value Rating) error {

	return r.SetMany([]string{path}, value)
}

func (r *Review) SetMany(paths []string, value Rating) error {

	if r.file == "" {
		return errors.New("triagem indisponível")
	}
	ratings := maps.Clone(r.ratings)
	for _, path := range paths {
		name := filepath.Base(path)
		if value == Neutral {
			delete(ratings, name)
		} else {
			ratings[name] = value
		}
	}

	dir := filepath.Dir(r.file)
	if err := os.MkdirAll(dir, 0700); err != nil {
		return err
	}
	f, err := os.CreateTemp(dir, "review-*.tmp")
	if err != nil {
		return err
	}
	defer os.Remove(f.Name())
	err = json.NewEncoder(f).Encode(ratings)
	if closeErr := f.Close(); err == nil {
		err = closeErr
	}
	if err != nil {
		return err
	}
	if err = os.Rename(f.Name(), r.file); err != nil {
		return err
	}

	r.ratings = ratings
	return nil
}

func (r Review) Select(paths []string, states ...Rating) []string {

	var selected []string
	for _, path := range paths {
		if slices.Contains(states, r.Get(path)) {
			selected = append(selected, path)
		}
	}
	return selected
}

type Report struct {
	Copied, Skipped int
	Errors          []string
}

func Export(ctx context.Context, paths []string, dst string, progress func(int)) Report {

	var report Report
	for i, path := range paths {
		if ctx.Err() != nil {
			break
		}
		err := copyExposure(ctx, path, filepath.Join(dst, filepath.Base(path)))
		switch {
		case err == nil:
			report.Copied++
		case errors.Is(err, os.ErrExist):
			report.Skipped++
		case errors.Is(err, context.Canceled):
			return report
		default:
			report.Errors = append(report.Errors, err.Error())
		}
		if progress != nil {
			progress(i + 1)
		}
	}
	return report
}

func copyExposure(ctx context.Context, src, dst string) (err error) {

	in, err := os.Open(src)
	if err != nil {
		return err
	}
	defer in.Close()
	info, err := in.Stat()
	if err != nil {
		return err
	}
	if !info.Mode().IsRegular() {
		return fmt.Errorf("arquivo irregular: %s", src)
	}
	out, err := os.OpenFile(dst, os.O_CREATE|os.O_WRONLY|os.O_EXCL, 0644)
	if err != nil {
		return err
	}
	defer func() {
		if e := out.Close(); err == nil {
			err = e
		}
		if err != nil {
			os.Remove(dst)
		}
	}()

	for remaining := info.Size(); remaining > 0; {
		if err = ctx.Err(); err != nil {
			return err
		}
		n, e := io.CopyN(out, in, min(remaining, 4<<20))
		if e != nil {
			return fmt.Errorf("%s: %w", src, e)
		}
		remaining -= n
	}
	return out.Sync()
}
