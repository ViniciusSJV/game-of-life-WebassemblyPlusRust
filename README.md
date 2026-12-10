<div align="center">

  <h1>🦀🕸 Game of Life — Rust + WebAssembly</h1>

  <strong>Implementação do <a href="https://pt.wikipedia.org/wiki/Jogo_da_vida">Jogo da Vida de Conway</a> em Rust, compilada para WebAssembly com <a href="https://github.com/rustwasm/wasm-pack">wasm-pack</a> e renderizada no navegador.</strong>

  <sub>Projeto de estudo baseado no <a href="https://rustwasm.github.io/book/game-of-life/introduction.html">tutorial do Rust and WebAssembly Book</a>, com algumas extensões próprias.</sub>

</div>

## Sobre

O universo é uma grade toroidal (as bordas se conectam) de **128 × 128** células, inicializada aleatoriamente com ~50% de células vivas. A lógica da simulação roda inteiramente em Rust/Wasm; o JavaScript só lê a memória das células (sem cópia) e desenha a grade.

A cada geração valem as regras clássicas:

1. Célula viva com menos de 2 vizinhas vivas morre (subpopulação).
2. Célula viva com 2 ou 3 vizinhas vivas sobrevive.
3. Célula viva com mais de 3 vizinhas vivas morre (superpopulação).
4. Célula morta com exatamente 3 vizinhas vivas nasce (reprodução).

## Funcionalidades

Além do que o tutorial cobre, o projeto adiciona:

- **Reiniciar** o universo com uma nova distribuição aleatória.
- **Inverter** todas as células de uma vez (vivas ↔ mortas).
- **Alternar** uma célula específica com um clique.
- **Inserir padrões** em uma posição da grade.
- **Profiling** de cada etapa do `tick` via `console.time` / `console.timeEnd`, visível na aba *Performance*/*Console* do navegador.

## API exposta ao JavaScript

| Método | Descrição |
| --- | --- |
| `Universe.new()` | Cria um universo 128×128 com células aleatórias. |
| `tick(range)` | Avança uma geração. `range` define a linha/coluna inicial processada (use `0` para a grade inteira). |
| `restart()` | Gera uma nova distribuição aleatória. |
| `render()` | Retorna a grade como texto (`◼` viva, `◻` morta). |
| `cells()` | Ponteiro para o buffer de células na memória do Wasm (1 byte por célula). |
| `width()` / `height()` | Dimensões do universo. |
| `set_width(w)` / `set_height(h)` | Redimensiona e zera todas as células. |
| `toggle_cell(row, col)` | Inverte o estado de uma célula. |
| `toggle_live_cell()` | Inverte o estado de todas as células. |
| `create_glider(row, col)` | Insere 3 células vivas em linha a partir de `(row, col)`. |
| `create_pulsar_gerator(row, col)` | Insere um padrão 3×3 de células ao redor de `(row, col)`, com extensões nas direções norte e sul. |

Para testes em Rust, `get_cells()` e `set_cells(&[(row, col)])` permitem ler e definir o estado do universo diretamente.

## Como rodar

### Pré-requisitos

- [Rust](https://www.rust-lang.org/tools/install) (com o target `wasm32-unknown-unknown`)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)
- [Node.js](https://nodejs.org/) e npm

### Build

```sh
wasm-pack build
```

O pacote gerado fica em `pkg/`.

### Executar no navegador

Seguindo a estrutura do tutorial, o frontend fica na pasta `www/`:

```sh
cd www
npm install
npm start
```

Depois é só abrir `http://localhost:8080`.

### Testes

```sh
wasm-pack test --headless --firefox
```

## Estrutura

```
├── src/
│   ├── lib.rs      # Universe, regras do jogo, padrões e Timer
│   └── utils.rs    # set_panic_hook (console_error_panic_hook)
├── tests/          # testes wasm-bindgen
└── www/            # frontend em JavaScript
```

## Tecnologias

- [`wasm-bindgen`](https://github.com/rustwasm/wasm-bindgen): ponte entre Rust e JavaScript
- [`js-sys`](https://docs.rs/js-sys): acesso a `Math.random()` para gerar o estado inicial
- [`web-sys`](https://docs.rs/web-sys): `console.log` e `console.time` para logs e profiling
- [`console_error_panic_hook`](https://github.com/rustwasm/console_error_panic_hook): panics legíveis no console
- [`wee_alloc`](https://github.com/rustwasm/wee_alloc) (opcional, feature `wee_alloc`): alocador otimizado para binários menores

## Créditos

Baseado no [Rust and WebAssembly Book](https://rustwasm.github.io/book/) e no template [`wasm-pack-template`](https://github.com/rustwasm/wasm-pack-template), do Rust and WebAssembly Working Group.

## Licença

Herdada do template original: [MIT](LICENSE_MIT) ou [Apache 2.0](LICENSE_APACHE), à sua escolha.
