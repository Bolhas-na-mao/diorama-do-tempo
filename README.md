# Diorama do Tempo

Um quintal em 3D sob a luz do Sol de qualquer hora, dia, latitude e inclinação do planeta.

Feito em Rust com [wgpu](https://wgpu.rs). Em desenvolvimento.

## Rodar

```bash
cargo run
```

### No navegador

Uma vez, para instalar as ferramentas:

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install --locked trunk
```

Depois, para abrir em `http://localhost:8080`:

```bash
trunk serve
```

## Guia

`guia/` é a documentação conceitual do Diorama (o que cada coisa significa, de onde vêm os dados, quais cálculos), publicada em `/guia/`. É feita com o [mdBook](https://rust-lang.github.io/mdBook/), e o Trunk a gera junto com o site (`Trunk.toml`). Uma vez:

```bash
cargo install --locked mdbook
```

Para ver só o guia enquanto escreve, em `http://localhost:3000`:

```bash
mdbook serve guia
```

Cada página é um arquivo em `guia/src/`, e a ordem fica em `guia/src/SUMMARY.md`.

## Dados

As estrelas vêm do [Yale Bright Star Catalog](http://tdc-www.harvard.edu/catalogs/bsc5.html), 5ª edição (Hoffleit e Warren, 1991), de domínio público. `src/stars.rs` é gerado por `tools/stars.py` com as estrelas até a magnitude 4,5. Para gerar de novo, baixe e descompacte `ybsc5.gz` e rode:

```bash
python3 tools/stars.py caminho/para/ybsc5 > src/stars.rs
```

Os continentes do globo vêm do [Natural Earth](https://www.naturalearthdata.com/) (1:110 milhões), também de domínio público. `src/land.rs` é gerado por `tools/land.py`, que simplifica os contornos. Para gerar de novo, baixe `ne_110m_land.geojson` e rode:

```bash
python3 tools/land.py caminho/para/ne_110m_land.geojson > src/land.rs
```
