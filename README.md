# potion-lang.org

The website of the [Potion](https://github.com/potion-language/potion)
language: the front page and the documentation. It is a folder of plain files
on GitHub Pages, made by the small Rust program in `src/`.

The documentation is not written here. It comes from `docs/` and `README.md` of
[potion](https://github.com/potion-language/potion), and from the READMEs of
[web](https://github.com/potion-language/web) and
[postgres](https://github.com/potion-language/postgres). Change it there.

The language tour is a site of its own, [tour](https://github.com/potion-language/tour).

## Try it

Clone `potion`, `web`, `postgres` and this repository side by side in one
folder. Then:

```bash
cargo run --release -- build
python3 -m http.server -d dist
```

and open http://localhost:8000.

## What is where

- `site.toml`: the menu of the documentation. `docs/language.md` is cut into a
  page for each `##` section. A new section that is not in `site.toml` still
  gets a page, at the end of "Programs", and the build prints a warning.
  It also warns about links that lead nowhere.
- `templates/home.html`: the front page, `templates/page.html`: what is around
  every page, `static/`: files that are copied as they are.
- `samples/`: the programs on the front page. Each `.out` file has a command
  and what it prints. `./check.sh` runs the commands again and compares, and
  `./check.sh --write` writes the files anew. Run it after a change to the language.

## Publishing

`.github/workflows/publish.yml` publishes the site after each push to `main`, and
every three hours for changes in the other repositories. To publish at
once, use "Run workflow" on the Actions page. It runs `./publish.sh`, which
builds the site and pushes its files to the branch `gh-pages`, which GitHub Pages
serves. The script also works by hand; it refuses work that is not on
GitHub yet.

GitHub stops the runs every three hours when this repository has had no
commit for 60 days. The Actions page then has a button that starts them again.

`static/CNAME` tells GitHub Pages the site's domain, and `static/.nojekyll` to
serve the files as they are.

`static/fredoka.woff2` is the typeface [Fredoka](https://fonts.google.com/specimen/Fredoka),
under the SIL Open Font License (`static/fredoka-LICENSE.txt`).
