package ui

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/dialog"
	"fyne.io/fyne/v2/widget"
)

func (w *Window) about() {

	content := container.NewVBox()
	if icon := fyne.CurrentApp().Icon(); icon != nil {
		logo := canvas.NewImageFromResource(icon)
		logo.FillMode = canvas.ImageFillContain
		logo.SetMinSize(fyne.NewSize(96, 96))
		content.Add(container.NewCenter(logo))
	}

	content.Add(widget.NewLabelWithStyle("Versão 1.0.1", fyne.TextAlignCenter, fyne.TextStyle{Bold: true}))
	content.Add(container.NewCenter(widget.NewLabel("Visualização e análise de imagens FITS")))
	content.Add(widget.NewSeparator())
	content.Add(container.NewCenter(widget.NewLabel("Desenvolvido por")))
	content.Add(widget.NewLabelWithStyle("Helder Guilherme Farias", fyne.TextAlignCenter, fyne.TextStyle{Bold: true}))

	dialog.ShowCustom("Sobre o AstroLens", "Fechar", content, w)
}
