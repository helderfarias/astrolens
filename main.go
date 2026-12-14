package main

import (
	"fyne.io/fyne/v2/app"
	"fyne.io/fyne/v2/theme"
	"github.com/helderfaris/fitsview/internal/ui"
	"os"
)

func main() {

	a := app.NewWithID("com.helderfaris.fitsview")
	a.Settings().SetTheme(theme.DarkTheme())
	w := ui.New(a)
	if len(os.Args) > 1 {
		w.Open(os.Args[1])
	}
	w.ShowAndRun()
}
