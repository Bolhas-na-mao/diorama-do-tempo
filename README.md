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
