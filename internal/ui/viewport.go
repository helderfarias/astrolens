package ui

import (
	"fmt"
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/widget"
	"github.com/helderfaris/astrolens/internal/imaging"
	"image"
	"image/color"
	"math"
)

type viewport struct {
	widget.BaseWidget
	owner *Window
	pic   *canvas.Image
	w, h  int
	ratio float64
}

func newViewport(owner *Window) *viewport {

	v := &viewport{owner: owner, pic: canvas.NewImageFromImage(image.NewRGBA(image.Rect(0, 0, 1, 1)))}
	v.pic.ScaleMode = canvas.ImageScalePixels
	v.ExtendBaseWidget(v)

	return v
}

func (v *viewport) CreateRenderer() fyne.WidgetRenderer {
	return widget.NewSimpleRenderer(container.NewStack(canvas.NewRectangle(color.NRGBA{8, 11, 16, 255}), v.pic))
}

func (v *viewport) Resize(s fyne.Size) {

	v.BaseWidget.Resize(s)
	oldW, oldH := v.w, v.h
	v.ratio = float64(v.owner.Canvas().Scale())
	v.w, v.h = int(math.Round(float64(s.Width)*v.ratio)), int(math.Round(float64(s.Height)*v.ratio))
	if v.w == oldW && v.h == oldH {
		return
	}
	v.owner.render()
}

func (v *viewport) MouseIn(e *desktop.MouseEvent) {
	v.MouseMoved(e)
}

func (v *viewport) MouseOut() {
	v.owner.pixel.SetText("")
}

func (v *viewport) MouseMoved(e *desktop.MouseEvent) {

	o := v.owner
	if o.frame == nil {
		return
	}
	x, y := o.view.Pixel(float64(e.Position.X)*v.ratio, float64(e.Position.Y)*v.ratio, v.w, v.h)
	if x < 0 || y < 0 || x >= o.frame.W || y >= o.frame.H {
		v.MouseOut()
		return
	}
	o.pixel.SetText(fmt.Sprintf("X %d   Y %d   Valor %g", x+1, y+1, o.frame.At(x, y)))
}

func (v *viewport) Dragged(e *fyne.DragEvent) {

	o := v.owner
	if o.frame == nil {
		return
	}
	o.fit = false
	o.view.X -= float64(e.Dragged.DX) * v.ratio / o.view.Scale
	o.view.Y += float64(e.Dragged.DY) * v.ratio / o.view.Scale
	o.render()
}

func (v *viewport) DragEnd() {}

func (v *viewport) Scrolled(e *fyne.ScrollEvent) {

	o := v.owner
	if o.frame == nil || e.Scrolled.DY == 0 {
		return
	}
	scale := o.view.Scale * math.Pow(1.2, math.Copysign(1, float64(e.Scrolled.DY)))
	o.fit = false
	o.view.Zoom(float64(e.Position.X)*v.ratio-float64(v.w)/2, float64(e.Position.Y)*v.ratio-float64(v.h)/2, min(128, max(.001, scale)))
	o.render()
}

func histogram(stats imaging.Stats) *image.RGBA {

	img := image.NewRGBA(image.Rect(0, 0, 256, 96))
	peak := 1
	for _, n := range stats.Bins {
		peak = max(peak, n)
	}
	for i, n := range stats.Bins {
		h := int(95 * math.Log1p(float64(n)) / math.Log1p(float64(peak)))
		for y := 96 - h; y < 96; y++ {
			for x := 2 * i; x < 2*i+2; x++ {
				img.SetRGBA(x, y, color.RGBA{93, 207, 209, 255})
			}
		}
	}

	return img
}
