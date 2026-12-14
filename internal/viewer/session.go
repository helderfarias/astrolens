package viewer

import (
	"fmt"
	"golang.org/x/text/collate"
	"golang.org/x/text/language"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

type Session struct {
	Paths []string
	Index int
}

func Browse(path string) Session {

	dir := filepath.Dir(path)
	files, _ := os.ReadDir(dir)
	paths := []string{path}
	for _, file := range files {
		p := filepath.Join(dir, file.Name())
		if file.IsDir() || p == path {
			continue
		}
		switch strings.ToLower(filepath.Ext(p)) {
		case ".fit", ".fits", ".fts":
			paths = append(paths, p)
		}
	}

	sorter := collate.New(language.Und, collate.Numeric, collate.IgnoreCase)
	slices.SortFunc(paths, sorter.CompareString)

	return Session{paths, slices.Index(paths, path)}
}

func (s *Session) Move(delta int) string {

	i := s.Index + delta
	if i < 0 || i >= len(s.Paths) {
		return ""
	}
	s.Index = i

	return s.Paths[i]
}

func Folder(dir string) (Session, error) {

	files, err := os.ReadDir(dir)
	if err != nil {
		return Session{}, err
	}
	for _, file := range files {
		if file.IsDir() {
			continue
		}
		switch strings.ToLower(filepath.Ext(file.Name())) {
		case ".fit", ".fits", ".fts":
			s := Browse(filepath.Join(dir, file.Name()))
			s.Index = 0
			return s, nil
		}
	}
	return Session{}, fmt.Errorf("nenhuma exposição FITS nesta pasta")
}
