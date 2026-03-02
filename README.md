# epub-wc

## Description

A CLI program to count words in EPUB files.

## Usage

```
$ epub-wc --help
A CLI program to count words in EPUB files

Usage: epub-wc [TARGETS]...

Arguments:
  [TARGETS]...  (Epub) files to count the words of. Supports and recursively walks directories

Options:
  -h, --help  Print help
```

On a directory:

```
$ epub-wc ~/Ebooks/A\ Certain\ Magical\ Index/
WordsCount {
    words: 1484294,
    characters: 9821911,
    whitespaces: 1519196,
    cjk: 0,
}
```

On a file:

```
$ epub-wc ./Zaregoto\ Series\ v08\ -\ Uprooted\ Radical\ \(Part\ Two\).epub 
WordsCount {
    words: 79598,
    characters: 551127,
    whitespaces: 102474,
    cjk: 0,
}
```

Many files/directories can be given at a time.
