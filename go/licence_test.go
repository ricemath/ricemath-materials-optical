package materialsoptical

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

func TestLicenceFilesExistInModule(t *testing.T) {
	for _, name := range licenceNames {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if len(data) == 0 {
			t.Fatalf("%s: file is empty", name)
		}
	}
}

func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		root := repoFile(t, name)
		local, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !bytes.Equal(root, local) {
			t.Fatalf("%s: go/ copy differs from the root file", name)
		}
	}
}
