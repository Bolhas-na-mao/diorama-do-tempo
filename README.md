<h1 align="center">Diorama do Tempo</h1>

<p align="center">
  Um quintal flutuando no espaço, iluminado pelo Sol de qualquer hora, dia e lugar do planeta.
</p>

<p align="center">
  <img src="docs/diorama.png" alt="O Diorama do Tempo: um quintal em 3D com casa, árvore e varal, o caminho do Sol em volta e, à direita, a bancada com o gráfico do ano, o mapa-múndi com o dia e a noite, o relógio e os dados do Sol." width="900">
</p>

<p align="center">
  Feito em <a href="https://www.rust-lang.org">Rust</a> com <a href="https://wgpu.rs">wgpu</a>. Roda no navegador e no computador.
  <br>
  Um experimento do <a href="https://bolhas.org">Bolhas na Mão</a>.
</p>

## O que dá para fazer

Escolha o dia do ano, a hora e a latitude, e veja o Sol, as sombras e o céu mudarem.

- O **Sol** fica na posição real, conferida com a calculadora solar da NOAA.
- O **céu** muda de cor pela física do espalhamento da luz no ar: azul ao meio-dia, dourado no fim da tarde, escuro à noite.
- As **estrelas** são as 904 mais brilhantes do céu, nas posições reais, girando com a hora e a latitude.
- O **caminho do Sol** mostra a volta inteira do dia e os caminhos dos solstícios.
- O **mapa-múndi** mostra onde é dia e onde é noite naquele momento.
- A **inclinação do eixo** pode ser trocada, para ver um planeta sem estações ou com estações extremas.

## Como funciona

O Diorama tem um [guia](guia/src/onde-esta-o-sol.md) que explica os conceitos por trás da cena: como se calcula a posição do Sol, por que existem as estações, por que o céu é azul. É escrito para quem quer entender, sem precisar saber programar.

<p align="center">
  <img src="docs/guia.png" alt="O guia do Diorama do Tempo, com o sumário à esquerda e a página Onde está o Sol, com texto e um diagrama." width="720">
</p>

## Rodar

No computador:

```bash
cargo run
```

No navegador, em `http://localhost:8080`, depois de instalar as ferramentas uma vez:

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install --locked trunk mdbook
```

```bash
trunk serve
```

O guia é gerado junto com o site, em `/guia/`. Para ver só o guia enquanto escreve, em `http://localhost:3000`:

```bash
mdbook serve guia
```

## Controles

| Onde | O que faz |
| --- | --- |
| Arrastar a cena | Gira a câmera |
| Roda do mouse | Aproxima e afasta |
| Gráfico do ano | Escolhe o dia |
| Mapa | Escolhe a latitude |
| Relógio | Escolhe a hora |
| Espaço, ou o botão Animar | Faz o tempo correr |
| C, ou "Caminho do Sol" | Mostra ou esconde o caminho |

## Dados

- **Estrelas:** [Yale Bright Star Catalog](http://tdc-www.harvard.edu/catalogs/bsc5.html), 5ª edição (Hoffleit e Warren, 1991), de domínio público. As estrelas até a magnitude 4,5 viram `src/stars.rs` por meio de `tools/stars.py`.
- **Continentes:** [Natural Earth](https://www.naturalearthdata.com/), escala 1:110 milhões, de domínio público. Os contornos simplificados viram `src/land.rs` por meio de `tools/land.py`.

Para gerar as duas tabelas de novo, baixe os arquivos originais e rode:

```bash
python3 tools/stars.py caminho/para/ybsc5 > src/stars.rs
```

```bash
python3 tools/land.py caminho/para/ne_110m_land.geojson > src/land.rs
```
