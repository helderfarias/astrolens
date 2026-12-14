package fits

import (
	"encoding/binary"
	"fmt"
	"io"
	"math"
	"os"
	"strconv"
	"strings"

	"github.com/astrogo/fitsio"
)

type Frame struct {
	W, H, Depth, HDU   int
	Cards              []string
	Keys               map[string]string
	raw                []byte
	scale, zero, blank float64
}

func Open(path string) (frame *Frame, err error) {

	file, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer file.Close()

	info, err := file.Stat()
	if err != nil {
		return nil, err
	}
	if !info.Mode().IsRegular() {
		return nil, fmt.Errorf("arquivo irregular")
	}

	// Some malformed cards cause the third-party decoder to panic.
	defer func() {
		if recover() != nil {
			frame = nil
			err = fmt.Errorf("cabeçalho FITS inválido")
		}
	}()

	for idx := 0; idx < 128; idx++ {
		start, _ := file.Seek(0, io.SeekCurrent)
		f := &Frame{HDU: idx, Keys: map[string]string{}}
		if err := f.header(file); err != nil {
			return nil, err
		}
		if idx == 0 && f.Keys["SIMPLE"] != "T" {
			return nil, fmt.Errorf("formato FITS inválido")
		}

		n, err := strconv.Atoi(f.Keys["NAXIS"])
		if err != nil || n < 0 || n > 999 || f.Keys["GROUPS"] == "T" {
			return nil, fmt.Errorf("eixos incompatíveis")
		}
		f.Depth, _ = strconv.Atoi(f.Keys["BITPIX"])
		size := map[int]int64{8: 1, 16: 2, 32: 4, -32: 4, -64: 8, 64: 8}[f.Depth]
		if size == 0 {
			return nil, fmt.Errorf("BITPIX inválido")
		}

		offset, _ := file.Seek(0, io.SeekCurrent)
		limit := (info.Size() - offset) / size
		count := int64(1)
		if n == 0 {
			count = 0
		}
		for i := 1; i <= n; i++ {
			dim, e := strconv.Atoi(f.Keys[fmt.Sprintf("NAXIS%d", i)])
			if e != nil || dim < 0 || dim > 1<<30 || dim > 0 && count > limit/int64(dim) {
				return nil, fmt.Errorf("dimensões inválidas ou arquivo truncado")
			}
			count *= int64(dim)
			if i == 1 {
				f.W = dim
			}
			if i == 2 {
				f.H = dim
			}
		}

		extra, e := strconv.ParseInt(defaultValue(f.Keys, "PCOUNT", "0"), 10, 64)
		if e != nil || extra < 0 || extra > limit-count || defaultValue(f.Keys, "GCOUNT", "1") != "1" {
			return nil, fmt.Errorf("tamanho de HDU inválido")
		}
		bytes := (count + extra) * size
		if n != 2 || count == 0 || f.Depth == 64 || idx > 0 && f.Keys["XTENSION"] != "IMAGE" {
			if _, err = file.Seek((bytes+2879)/2880*2880, io.SeekCurrent); err != nil {
				return nil, err
			}
			continue
		}
		if bytes > 512<<20 || extra != 0 {
			return nil, fmt.Errorf("imagem incompatível ou maior que 512 MiB")
		}

		if _, err = file.Seek(start, io.SeekStart); err != nil {
			return nil, err
		}
		hdu, err := fitsio.NewDecoder(file).DecodeHDU()
		if err != nil {
			return nil, err
		}

		f.raw = hdu.(fitsio.Image).Raw()
		if int64(len(f.raw)) != bytes {
			return nil, fmt.Errorf("imagem incompleta")
		}
		f.scale, err = number(defaultValue(f.Keys, "BSCALE", "1"))
		if err != nil {
			return nil, err
		}
		f.zero, err = number(defaultValue(f.Keys, "BZERO", "0"))
		if err != nil {
			return nil, err
		}
		f.blank = math.NaN()
		if s, ok := f.Keys["BLANK"]; ok && f.Depth > 0 {
			f.blank, err = number(s)
			if err != nil {
				return nil, err
			}
		}

		return f, nil
	}

	return nil, fmt.Errorf("nenhuma imagem 2D compatível")
}

func defaultValue(m map[string]string, k, d string) string {
	if s, ok := m[k]; ok {
		return s
	}
	return d
}

func number(s string) (float64, error) {
	return strconv.ParseFloat(strings.ReplaceAll(s, "D", "E"), 64)
}

func (f *Frame) header(r io.Reader) error {

	var block [2880]byte
	for len(f.Cards) < 16384 {
		if _, err := io.ReadFull(r, block[:]); err != nil {
			return fmt.Errorf("sem imagem 2D ou cabeçalho incompleto: %w", err)
		}
		for i := 0; i < len(block); i += 80 {
			c := string(block[i : i+80])
			key := strings.TrimSpace(c[:8])
			f.Cards = append(f.Cards, strings.TrimRight(c, " "))
			if key == "END" {
				return nil
			}
			if c[8] != '=' {
				continue
			}
			if _, ok := f.Keys[key]; ok && (strings.HasPrefix(key, "NAXIS") || key == "BITPIX" || key == "XTENSION") {
				return fmt.Errorf("chave duplicada: %s", key)
			}
			v, _, _ := strings.Cut(c[9:], "/")
			f.Keys[key] = strings.Trim(v, " '")
		}
	}

	return fmt.Errorf("cabeçalho excessivo")
}

// At uses zero-based coordinates from the bottom left.
func (f *Frame) At(x, y int) float64 {

	if x < 0 || x >= f.W || y < 0 || y >= f.H {
		return math.NaN()
	}
	i := y*f.W + x
	b := binary.BigEndian
	var v float64
	switch f.Depth {
	case 8:
		v = float64(f.raw[i])
	case 16:
		v = float64(int16(b.Uint16(f.raw[i*2:])))
	case 32:
		v = float64(int32(b.Uint32(f.raw[i*4:])))
	case -32:
		v = float64(math.Float32frombits(b.Uint32(f.raw[i*4:])))
	case -64:
		v = math.Float64frombits(b.Uint64(f.raw[i*8:]))
	}
	if v == f.blank {
		return math.NaN()
	}

	return v*f.scale + f.zero
}
