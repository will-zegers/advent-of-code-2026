package main
import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func main() {
	if len(os.Args) < 2 {
		usage(os.Args[0])
		return;
	}

	filename := os.Args[1]

	file, err := os.Open(filename)
	if err != nil {
		fmt.Printf("Could not open file '%s': ", filename)
		fmt.Println(err)
		return
	}
	defer file.Close()

	instructions := 0
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		line := scanner.Text()
		instructions += findShortest(line)
	}
	fmt.Println(instructions)

	if err := scanner.Err(); err != nil {
		fmt.Printf("Error reading from file '%s': ", filename)
		fmt.Println(err)
	}
}

// Try larger and larger window sizes to find the minimum repeated pattern size
// to produce the full barcode
func findShortest(barcode string) int {
	windowSize := 1
	for {
		var pattern strings.Builder
		for range windowSize {
			pattern.WriteByte('?')
		}

		if tryWindow(barcode, pattern.String()) {
			return len(pattern.String())
		}

		windowSize += 1
	}
}

// Move the 'pattern' across discrete windows of 'barcode', and fill in unknown '?' values
// If at any point there is a mismatch in letters between 'barcode' and 'window', this
// window size fails so return false. If, on the other hand, we get to or past the end
// of barcode without mismatches, this window size works so return true
func tryWindow(barcode string, pattern string) bool {
	windowSize := len(pattern)
	for i := 0; i < len(barcode); i += windowSize {
		for j := range windowSize {
			if j + i >= len(barcode) {
				return true // we've run past the end of barcode, so return success
			}

			if pattern[j] == '?' && barcode[i + j] != '?' {
				color := barcode[i + j]
				pattern = replaceAtIndex(pattern, j, color) // fill in the color
			} else if barcode[i + j] != '?' && (pattern[j] != barcode[i + j]) {
				return false
			}
		}
	}
	return true
}

// Replace the character and 'index' with 'color'
func replaceAtIndex(pattern string, index int, color byte) string {
	return pattern[:index] + string(color) + pattern[index + 1:]
}

func usage(name string) {
	fmt.Printf("usage: %s <filename>\n", name)
}
