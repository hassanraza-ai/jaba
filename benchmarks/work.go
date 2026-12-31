package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
	"unicode/utf8"
)

func num(text string) int64 {
	n, err := strconv.ParseInt(text, 10, 64)
	if err != nil {
		panic(err)
	}
	return n
}
func cycle(x int64) int64 {
	for i := 0; i < 10000; i++ {
		x = (x*17 + 3) % 1000003
	}
	return x
}

type pupil struct {
	id   int64
	name string
	mark int64
}

func lines(name string) []string {
	data, err := os.ReadFile(name)
	if err != nil {
		panic(err)
	}
	return strings.Split(strings.TrimSuffix(string(data), "\n"), "\n")
}
func request(line string) string {
	if _, text, ok := strings.Cut(line, "|"); ok {
		return fmt.Sprint(utf8.RuneCountInString(text))
	}
	n := num(line)
	var total int64
	switch {
	case n == 0:
		return "0"
	case n < 2000:
		total = cycle(n)
	case n < 3000:
		xs := make([]int64, 1024)
		for i := range xs {
			xs[i] = (int64(i)*37 + n) % 101
		}
		for i := 0; i < 512; i++ {
			xs[i], xs[1023-i] = xs[1023-i], xs[i]
		}
		for i, x := range xs {
			total += x * int64(i+1)
		}
	case n == 3000:
		for _, s := range lines("scores.txt") {
			total += num(s)
		}
	case n < 5000:
		results := make(chan int64, 4)
		for i := int64(0); i < 4; i++ {
			go func(x int64) { results <- cycle(x) }(n + i)
		}
		for i := 0; i < 4; i++ {
			total += <-results
		}
	default:
		pupils := make([]pupil, 0, 256)
		for _, row := range lines("school.txt") {
			p := strings.Split(row, ",")
			pupils = append(pupils, pupil{num(p[0]), p[1], num(p[2])})
		}
		graded, absent, missing := 0, 0, 0
		for _, p := range pupils {
			switch p.mark {
			case -1:
				absent++
			case -2:
				missing++
			default:
				graded++
				total += p.mark
			}
		}
		return fmt.Sprint(graded, " ", absent, " ", missing, " ", total)
	}
	return fmt.Sprint(total)
}
func main() {
	input := bufio.NewScanner(os.Stdin)
	for input.Scan() {
		fmt.Println(request(input.Text()))
	}
	if err := input.Err(); err != nil {
		panic(err)
	}
}
