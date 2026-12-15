// Package fixture reads the shared generated reference tables.
package fixture

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table holds the column names and unparsed fields of a fixture.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a tab-separated table, skipping comment lines beginning with #.
func Read(path string) (*Table, error) {
	// The caller chooses the fixture path.
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		return nil, err
	}
	return parse(data)
}

// ReadFS reads a table from a caller-selected filesystem.
func ReadFS(files fs.FS, name string) (*Table, error) {
	data, err := fs.ReadFile(files, name)
	if err != nil {
		return nil, err
	}
	return parse(data)
}

func parse(data []byte) (*Table, error) {
	table := &Table{}
	scanner := bufio.NewScanner(bytes.NewReader(data))
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture: got %d fields, want %d", len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, err
	}
	if table.Columns == nil {
		return nil, errors.New("fixture: missing header")
	}
	return table, nil
}

// Col returns the index of name, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number, including nan and signed infinities; - is absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; - denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, field := range fields {
		value, ok, err := Float(field)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, errors.New("fixture: missing list element")
		}
		values[i] = value
	}
	return values, nil
}
