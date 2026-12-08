# knightleo602.github.io

Personal site, served at <https://knightleo602.github.io/>. A static page in `site/`, deployed to
GitHub Pages by `.github/workflows/deploy.yml` on every push to `main`. No build step.

To preview locally:

```sh
python3 -m http.server --directory site
```

The visuals follow the KnightLauncher design system (Default preset colours, type scale and
focus ring).

`portfolio.tex` is the LaTeX source of the CV, and the site's content comes from it. After editing it, run
`tectonic portfolio.tex` (or `pdflatex`) and copy the PDF to `site/Leonardo-Matthew-Knight-CV.pdf`, which the
site offers as a download.

## License

Copyright (c) Knight Leo

The code is licensed under the MIT license ([LICENSE](./LICENSE)).

Chakra Petch (`site/fonts`) is copyright 2018 The Chakra Petch Project Authors and licensed under
the [SIL Open Font License 1.1](https://openfontlicense.org). The files are Latin subsets of the
original and keep its copyright and license in their metadata.
