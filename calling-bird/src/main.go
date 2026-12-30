package main
import (
	"bufio"
	"fmt"
	"os"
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

// Finds the shortest pattern of repeating characters to generate 'barcode'
// and returns the length of the pattern
func findShortest(barcode string) int {
	var pattern string
	windowSize := 1

	outer: for range len(barcode) {
		for pattern = range generatePattern(barcode, windowSize) {
			if tryPattern(barcode, pattern) {
				break outer
			}
		}
		windowSize += 1
	}

	return len(pattern)
}

// Uses a sliding window to see if 'barcode' is a string of repeated 'pattern'
func tryPattern(barcode string, pattern string) bool {
	windowSize := len(pattern)
	for i := 0; i < len(barcode); i += windowSize {
		for j := range windowSize {
			if i + j >= len(barcode) { return true } // all good upto the end of 'barcode', so success
			if barcode[i + j] != pattern[j] && barcode[i + j] != '?' {
				return false
			}
		}
	}

	return true // no mismatches, all good
}

// Generator to produce pattern candidate of length 'windowSize'
func generatePattern(barcode string, windowSize int) <- chan string {
	pattern := ""
	ch := make(chan string)

	go func() {
		generatePatternRec(barcode, windowSize, pattern, ch)
		close(ch)
	}()

	return ch
}

// Recursive function to build a pattern of size 'windowSize'
func generatePatternRec(barcode string, windowSize int, pattern string, ch chan string) {
	if barcode[0] == '?' { // for wildcard '?', recursively iterate through all possible choice for this character
		for _, c := range "roygbv" {
			if windowSize == 1 {
				ch <- pattern + string(c)
			} else {
				generatePatternRec(barcode[1:], windowSize - 1, pattern + string(c), ch)
			}
		}
	} else { // pin this character to what's in that position in 'barcode'
		if windowSize == 1 {
			ch <- pattern + string(barcode[0])
		} else {
			generatePatternRec(barcode[1:], windowSize - 1, pattern + string(barcode[0]), ch)
		}
	}
}

func usage(name string) {
	fmt.Printf("usage: %s <filename>\n", name)
}
