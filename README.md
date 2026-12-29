# potion-lang.org

The website of the [Potion](https://github.com/potion-language/potion)
language: the front page and the documentation. It is a folder of plain files
on GitHub Pages, made by the program in `src/`, which is written in Potion.

The documentation is not written here. It comes from `docs/` and `README.md` of
[potion](https://github.com/potion-language/potion), and from the READMEs of
[web](https://github.com/potion-language/web) and
[postgres](https://github.com/potion-language/postgres). Change it there.

The language tour is a site of its own, [tour](https://github.com/potion-language/tour).

## Try it

Clone `potion`, `web`, `postgres` and this repository side by side in one
folder. With [`potion` and Erlang](https://potion-lang.org/docs/getting-started/) installed:

```bash
potion run Site build
python3 -m http.server -d dist
```

and open http://localhost:8000.

## What is where

- `src/Contents.potion`: the menu of the documentation. `docs/language.md` is
  cut into a page for each `##` section. A new section that is not listed there
  still gets a page, at the end of "Programs", and the build prints a warning.
  It also warns about links that lead nowhere.
- `src/Home.potion`: the front page, `src/Pages.potion`: the other pages and
  what is around every page, `static/`: files that are copied as they are.
- `src/Docs.potion`, `src/Section.potion`: from Markdown to pages and links,
  `src/Highlight.potion`: the colours of code. `potion test` runs their tests.
- `samples/`: the programs on the front page. Each `.out` file has a command
  and what it prints. `./check.sh` runs the commands again and compares, and
  `./check.sh --write` writes the files anew. Run it after a change to the language.

## Publishing

`.github/workflows/publish.yml` builds and publishes the site after each push to
`main`, and every three hours for changes in the other repositories. To
publish at once, use "Run workflow" on the Actions page. In the settings of
GitHub Pages, "Source" is "GitHub Actions"; the domain is set there too.

The workflow builds the site with the compiler of the commit in `potion-commit`,
so a change to the language cannot break it; the documentation is always the
newest. When `potion test` and `./check.sh` pass with a newer compiler, name its
commit there: `git -C ../potion rev-parse HEAD >potion-commit`.

GitHub stops the runs every three hours when this repository has had no
commit for 60 days. The Actions page then has a button that starts them again.

`static/fredoka.woff2` is the typeface [Fredoka](https://fonts.google.com/specimen/Fredoka),
under the SIL Open Font License (`static/fredoka-LICENSE.txt`).
