package materialsoptical

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// docsExampleProblems checks the marked examples without changing either file.
func docsExampleProblems(doc, source string) []string {
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)`)
	examples := pattern.FindAllStringSubmatch(source, -1)
	problems := make([]string, 0)
	if len(examples) != 2 {
		problems = append(problems, fmt.Sprintf("marked examples: got %d, want 2", len(examples)))
	}
	var outputs strings.Builder
	for _, example := range examples {
		code := strings.TrimPrefix(strings.ReplaceAll(example[2], "\n\t", "\n"), "\t")
		if !strings.Contains(doc, "```go\n"+code+"```\n") {
			problems = append(problems, example[1]+": marked code missing from go block")
		}
		for _, line := range strings.Split(strings.TrimSuffix(example[3], "\n"), "\n") {
			outputs.WriteString(strings.TrimPrefix(line, "\t// "))
			outputs.WriteByte('\n')
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, after, found := strings.Cut(doc, marker)
	got, _, closed := strings.Cut(after, "```\n")
	if !found || !closed {
		return append(problems, "missing expected output text block")
	}
	wantLines := strings.Split(strings.TrimSuffix(outputs.String(), "\n"), "\n")
	gotLines := strings.Split(strings.TrimSuffix(got, "\n"), "\n")
	for i, want := range wantLines {
		if i >= len(gotLines) {
			problems = append(problems, fmt.Sprintf("output line %d: missing; want %q", i+1, want))
		} else if gotLines[i] != want {
			problems = append(problems, fmt.Sprintf("output line %d: got %q, want %q", i+1, gotLines[i], want))
		}
	}
	if len(gotLines) > len(wantLines) {
		problems = append(problems, "unexpected extra output lines")
	}
	return problems
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "example_test.go")
	for _, problem := range docsExampleProblems(doc, source) {
		t.Error(problem)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "tabulated_test.go")
	_, mapping, found := strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(t *testing.T) {")
	if !found {
		t.Fatal("missing Rust-to-Go coverage map")
	}
	mapping, _, _ = strings.Cut(mapping, "\n\tpattern :=")
	names := regexp.MustCompile(`"[a-z0-9_]+":\s*([A-Z][A-Za-z0-9]+)`).FindAllStringSubmatch(mapping, -1)
	if len(names) != 46 {
		t.Fatalf("coverage map: got %d functions, want 46", len(names))
	}
	for _, name := range names {
		if !strings.Contains(doc, "`"+name[1]+"`") {
			t.Errorf("document missing Go function %s", name[1])
		}
	}
}

func TestDocsGoReportsChangedOutputLine(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "example_test.go")
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, found := strings.Cut(doc, marker)
	if !found {
		t.Fatal("missing output marker")
	}
	line, _, _ := strings.Cut(after, "\n")
	changed := before + marker + strings.Replace(after, line, "changed output", 1)
	problems := docsExampleProblems(changed, source)
	if len(problems) != 1 || !strings.Contains(problems[0], `output line 1: got "changed output"`) {
		t.Fatalf("changed output must name its line: %v", problems)
	}
}

func TestReadmeHasSectionsInOrder(t *testing.T) {
	doc := readDocsFile(t, "README.md")
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/materials-optical.svg)](https://pkg.go.dev/ricemath.com/materials-optical)"
	if !strings.Contains(doc, badge) {
		t.Error("missing Go Reference badge")
	}
	headings := []string{
		"# materialsoptical, for Go", "**Languages:**", "## Install", "## Quick start", "## Functions",
		"## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help",
		"## Technical notes", "<!-- user-page -->",
	}
	pos := 0
	for _, heading := range headings {
		needle := heading + "\n"
		if strings.HasPrefix(heading, "**Languages") {
			needle = heading
		}
		i := strings.Index(doc[pos:], needle)
		if i < 0 {
			t.Fatalf("heading %q missing or out of order", heading)
		}
		pos += i + len(heading)
	}
}

// readmeExampleProblems compares the README blocks with the first marked example.
func readmeExampleProblems(doc, source string) []string {
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)`)
	first := pattern.FindStringSubmatch(source)
	if first == nil {
		return []string{"no marked example in example_test.go"}
	}
	code := strings.TrimPrefix(strings.ReplaceAll(first[2], "\n\t", "\n"), "\t")
	_, after, _ := strings.Cut(doc, "```go\npackage main\n")
	block, _, _ := strings.Cut(after, "```\n")
	skip := map[string]bool{
		"package main": true, "func main() {": true, "import (": true,
		")": true, "\"fmt\"": true, "": true,
	}
	var kept strings.Builder
	for _, line := range strings.SplitAfter(block, "\n") {
		trimmed := strings.TrimSpace(line)
		if skip[trimmed] || line == "}\n" || strings.HasPrefix(trimmed, "materialsoptical \"") {
			continue
		}
		kept.WriteString(strings.TrimPrefix(line, "\t"))
	}
	problems := make([]string, 0)
	if !strings.Contains(kept.String(), strings.ReplaceAll(code, "\n\n", "\n")) {
		problems = append(problems, "go block lacks the first marked example")
	}
	_, textAfter, found := strings.Cut(doc, "```text\n")
	got, _, closed := strings.Cut(textAfter, "```\n")
	if !found || !closed {
		return append(problems, "missing text block")
	}
	want := make([]string, 0)
	for _, line := range strings.Split(strings.TrimSuffix(first[3], "\n"), "\n") {
		want = append(want, strings.TrimPrefix(line, "\t// "))
	}
	gotLines := strings.Split(strings.TrimSuffix(got, "\n"), "\n")
	for i, w := range want {
		if i >= len(gotLines) {
			problems = append(problems, fmt.Sprintf("output line %d: missing; want %q", i+1, w))
		} else if gotLines[i] != w {
			problems = append(problems, fmt.Sprintf("output line %d: got %q, want %q", i+1, gotLines[i], w))
		}
	}
	if len(gotLines) > len(want) {
		problems = append(problems, "unexpected extra output lines")
	}
	return problems
}

func TestReadmeHoldsTheFirstExample(t *testing.T) {
	for _, problem := range readmeExampleProblems(readDocsFile(t, "README.md"), readDocsFile(t, "example_test.go")) {
		t.Error(problem)
	}
}

func TestReadmeReportsChangedOutputLine(t *testing.T) {
	doc := readDocsFile(t, "README.md")
	changed := strings.Replace(doc, "eps = -693.5912291", "changed output", 1)
	problems := readmeExampleProblems(changed, readDocsFile(t, "example_test.go"))
	if len(problems) != 1 || !strings.Contains(problems[0], `output line 1: got "changed output`) {
		t.Fatalf("changed output must name its line: %v", problems)
	}
}

func TestDocLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := regexp.MustCompile("(?s)```.*?```").ReplaceAllString(readDocsFile(t, name), "")
		text = regexp.MustCompile("`[^`\n]*`").ReplaceAllString(text, "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is neither relative to go/ nor https", name, target)
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersionIsVersion(t *testing.T) {
	doc := readDocsFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if m == nil || m[1] != Version {
		t.Fatalf("top version: got %v, want %s", m, Version)
	}
	if !strings.Contains(doc, "go/v<version>") {
		t.Error("missing tag form go/v<version>")
	}
}

func TestNoReplaceLineInGoFolder(t *testing.T) {
	banned := []string{"replace " + "ricemath.com/materials-optical", "github.com/ricemath/ricemath-materials-optical" + "-rust/go"}
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		if entry.IsDir() {
			continue
		}
		data := readDocsFile(t, entry.Name())
		for _, text := range banned {
			if strings.Contains(data, text) {
				t.Errorf("%s names %q", entry.Name(), text)
			}
		}
	}
}
