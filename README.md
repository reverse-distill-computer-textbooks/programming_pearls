# Programming Pearls: study companion

Original section-by-section notes for Jon Bentley’s *Programming Pearls*, second edition (Addison-Wesley, 1999, paperback ISBN 9780201657883). The 15 columns and their 108 numbered topics follow the publisher’s order; section labels and explanations are original. The epilog pages give independent retrospective exercises, and five appendix companions extend the main columns. This is an unofficial guide, not a replacement for the book, its problem sets, or its code.

## Read or search

Run `python3 -m http.server 8000` from the repository root and open [the local reader](http://localhost:8000). It loads pinned Markdown, sanitizer, and syntax-highlighting libraries from public CDNs. No Pages deployment is configured. The Markdown files also work directly on GitHub.

## Run the examples

```sh
python3 examples/python/intervals.py
cargo test --manifest-path examples/rust/Cargo.toml -- --nocapture
cargo run --manifest-path examples/rust/Cargo.toml
```

The paired examples use only the standard libraries (Python 3.10+ and Rust with Cargo). Each language checks 3,280 signed-margin traces against direct endpoint enumeration, and 26,240 sorted-input queries against a linear lower-bound oracle. It also enumerates all 60 reservoir draw paths for a 2-of-5 sample. This small exact test checks the selection logic, not an RNG or a general proof. Rust uses a wide accumulator; Python integers grow as needed.

Start with [the search invariant](chapters/04.md), [the signed-margin lab](chapters/08.md), or [sampling without replacement](chapters/12.md). The appendix on searching includes a separate, original C++17 illustration.

## Edition and sources

- [Addison-Wesley print edition](https://www.informit.com/store/programming-pearls-9780201657883)
- [Publisher-supplied ebook contents](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html)
- [Bentley’s first-to-second-edition comparison in the publisher preview](https://api.pageplace.de/preview/DT0400.9780134498027_A26843682/preview-9780134498027_A26843682.pdf#page=8)

The license applies to the original materials in this repository, not to Bentley’s book or its companion code.

## Chapter index


### Part I · Preliminaries

- [01 · Cracking the Oyster](chapters/01.md)
- [02 · Aha! Algorithms](chapters/02.md)
- [03 · Data Structures Programs](chapters/03.md)
- [04 · Writing Correct Programs](chapters/04.md)
- [05 · A Small Matter of Programming](chapters/05.md)

### Part II · Performance

- [06 · Perspective on Performance](chapters/06.md)
- [07 · The Back of the Envelope](chapters/07.md)
- [08 · Algorithm Design Techniques](chapters/08.md)
- [09 · Code Tuning](chapters/09.md)
- [10 · Squeezing Space](chapters/10.md)

### Part III · The Product

- [11 · Sorting](chapters/11.md)
- [12 · A Sample Problem](chapters/12.md)
- [13 · Searching](chapters/13.md)
- [14 · Heaps](chapters/14.md)
- [15 · Strings of Pearls](chapters/15.md)

### Epilogs

- [Epilog to the first edition: keep a design notebook](chapters/epilog-1.md)
- [Epilog to the second edition: revisit an old decision](chapters/epilog-2.md)

### Appendices

- [Appendix 1: An algorithm selection map](chapters/appendix-1.md)
- [Appendix 2: An original estimation quiz](chapters/appendix-2.md)
- [Appendix 3: Model cost before tuning](chapters/appendix-3.md)
- [Appendix 4: A code-tuning decision checklist](chapters/appendix-4.md)
- [Appendix 5: C++ interfaces for searching](chapters/appendix-5.md)
