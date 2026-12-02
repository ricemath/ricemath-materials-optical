// Package fixture reads the shared generated reference tables without changing tolerances.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds tab-separated column names and rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a fixture, skipping comment lines and rejecting malformed rows.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // The fixture reader intentionally accepts caller-selected paths.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		switch {
		case table.Columns == nil && line != "":
			table.Columns = fields
		case table.Columns == nil || len(fields) != len(table.Columns):
			return nil, fmt.Errorf("fixture line %d: invalid field count", i+1)
		default:
			table.Rows = append(table.Rows, fields)
		}
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the index of name, or -1 if absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a value; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, text := range fields {
		v, err := strconv.ParseFloat(text, 64)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", i, err)
		}
		values[i] = v
	}
	return values, nil
}
