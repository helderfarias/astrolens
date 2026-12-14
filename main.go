package main

import (
	_ "embed"
	"os"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/app"
	"fyne.io/fyne/v2/theme"
	"github.com/helderfaris/astrolens/internal/ui"
)

//go:embed assets/AstroLens.png
var appIcon []byte

func main() {

	a := app.NewWithID("com.helderfaris.astrolens")
	a.SetIcon(fyne.NewStaticResource("AstroLens.png", appIcon))
	a.Settings().SetTheme(theme.DarkTheme())
	w := ui.New(a)
	if len(os.Args) > 1 {
		w.Open(os.Args[1])
	}
	w.ShowAndRun()
}
