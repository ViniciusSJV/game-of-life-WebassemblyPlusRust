<div align="center">

  <h1>🦀🕸 Game of Life — Rust + WebAssembly</h1>

  <strong>Implementação do <a href="https://pt.wikipedia.org/wiki/Jogo_da_vida">Jogo da Vida de Conway</a> em Rust, compilada para WebAssembly com <a href="https://github.com/rustwasm/wasm-pack">wasm-pack</a> e renderizada no navegador.</strong>

  <sub>Projeto de estudo baseado no <a href="https://rustwasm.github.io/book/game-of-life/introduction.html">tutorial do Rust and WebAssembly Book</a>, com algumas extensões próprias.</sub>

</div>

## Demonstração

[![Projeto rodando no navegador](https://img.youtube.com/vi/sR8yTEU06is/hqdefault.jpg)](https://www.youtube.com/watch?v=sR8yTEU06is)

▶ [Assista ao projeto rodando no YouTube](https://www.youtube.com/watch?v=sR8yTEU06is)

## Sobre

O universo é uma grade toroidal (as bordas se conectam) de **128 × 128** células, inicializada aleatoriamente com ~50% de células vivas. A lógica da simulação roda inteiramente em Rust/Wasm; o JavaScript só lê a memória das células (sem cópia) e desenha a grade.

Por padrão valem as regras clássicas de Conway (`B3/S23`):

1. Célula viva com menos de 2 vizinhas vivas morre (subpopulação).
2. Célula viva com 2 ou 3 vizinhas vivas sobrevive.
3. Célula viva com mais de 3 vizinhas vivas morre (superpopulação).
4. Célula morta com exatamente 3 vizinhas vivas nasce (reprodução).

## Funcionalidades

Além do que o tutorial cobre, o projeto adiciona:

- **Padrões clássicos** prontos: Blinker, Glider, LWSS, Pulsar e Gosper Glider Gun.
- **Padrões em RLE**: insere qualquer padrão no formato usado pelo [LifeWiki](https://conwaylife.com/wiki/) e pelo Golly.
- **Regras configuráveis** na notação B/S, como `B36/S23` (HighLife), `B2/S` (Seeds) e `B3678/S34678` (Day & Night).
- **Reiniciar**, **limpar** e **inverter** o universo (vivas ↔ mortas).
- **Editar células** com um clique (alternar ou definir).
- **Contadores** de geração e de população.
- **Bordas conectadas**: padrões inseridos perto da borda continuam do outro lado.
- **Profiling** opcional do `tick` via `console.time` / `console.timeEnd`.
- O `tick` reaproveita um buffer da próxima geração, sem alocar memória a cada passo.

## API exposta ao JavaScript

| Método | Descrição |
| --- | --- |
| `Universe.new()` | Cria um universo 128×128 com ~50% de células vivas. |
| `Universe.with_size(w, h)` | Cria um universo vazio do tamanho dado. |
| `tick()` | Avança uma geração. |
| `tick_many(n)` | Avança `n` gerações de uma vez. |
| `set_rules(rule)` / `rules()` | Define ou lê as regras em notação B/S (ex.: `"B3/S23"`). Lança erro se a regra for inválida. |
| `randomize(density)` | Preenche ao acaso; `density` vai de `0.0` a `1.0`. |
| `restart()` | Nova distribuição aleatória com densidade de 50%. |
| `clear()` | Mata todas as células. |
| `invert()` | Inverte todas as células. `toggle_live_cell()` faz o mesmo e existe só por compatibilidade. |
| `toggle_cell(row, col)` | Inverte o estado de uma célula. |
| `set_cell(row, col, alive)` | Define o estado de uma célula. |
| `insert_pattern(Pattern, row, col)` | Insere um padrão clássico centralizado em `(row, col)`. |
| `insert_rle(rle, row, col)` | Insere um padrão em RLE centralizado em `(row, col)`. Lança erro se o RLE for inválido. |
| `create_glider(row, col)` | Atalho para `insert_pattern(Pattern.Glider, row, col)`. |
| `width()` / `height()` | Dimensões do universo. |
| `set_width(w)` / `set_height(h)` | Redimensiona e mata todas as células. |
| `cells()` | Ponteiro para o buffer de células na memória do Wasm (1 byte por célula). |
| `generation()` | Gerações desde o último reinício. |
| `population()` | Número de células vivas. |
| `render()` | Retorna a grade como texto (`◼` viva, `◻` morta). |
| `set_profiling(enabled)` | Liga ou desliga a medição de tempo do `tick` no console. |

`Pattern` é um enum com `Blinker`, `Glider`, `Lwss`, `Pulsar` e `GosperGliderGun`.

Só no Rust (para testes), `get_cells()` e `set_cells(&[(row, col)])` leem e definem o estado do universo diretamente.

### Exemplo

```js
import init, { Universe, Pattern } from "./pkg/wasm_game_of_life.js";

const wasm = await init();
const universe = Universe.new();
universe.insert_pattern(Pattern.GosperGliderGun, 20, 30);
universe.tick();

// Lê as células direto da memória do Wasm, sem cópia.
const cells = new Uint8Array(
  wasm.memory.buffer,
  universe.cells(),
  universe.width() * universe.height(),
);
```

## Como rodar

### Pré-requisitos

- [Rust](https://www.rust-lang.org/tools/install) com o target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/) (`cargo install wasm-pack`)
- [Node.js](https://nodejs.org/) e npm

### Build

```sh
wasm-pack build
```

O pacote gerado fica em `pkg/`. Para importar direto numa página HTML, sem bundler, use `wasm-pack build --target web`.

### Executar no navegador

Seguindo a estrutura do tutorial, o frontend fica na pasta `www/`:

```sh
cd www
npm install
npm start
```

Depois é só abrir `http://localhost:8080`.

> **Atenção:** `www/` está registrada como submódulo do git, mas o repositório não tem `.gitmodules`, então a pasta vem vazia num clone. Sem ela, gere o pacote com `wasm-pack build --target web`, crie uma página que use o exemplo acima e sirva a pasta com qualquer servidor estático (por exemplo, `npx http-server`).

### Testes

Todos os testes ficam na pasta `tests/`:

```sh
# Simulação, padrões, regras e RLE (roda sem navegador)
cargo test

# Testes que dependem do navegador (Math.random do JS)
wasm-pack test --headless --firefox   # ou --chrome
```

## Estrutura

```
├── src/
│   ├── lib.rs        # Universe, regras, padrões, parser de RLE e Timer
│   └── utils.rs      # set_panic_hook (console_error_panic_hook)
├── tests/
│   ├── universe.rs   # testes da simulação (cargo test)
│   └── web.rs        # testes no navegador (wasm-pack test)
└── www/              # frontend em JavaScript (submódulo)
```

## Tecnologias

- [`wasm-bindgen`](https://github.com/rustwasm/wasm-bindgen): ponte entre Rust e JavaScript
- [`js-sys`](https://docs.rs/js-sys): acesso a `Math.random()` para gerar o estado inicial
- [`web-sys`](https://docs.rs/web-sys): `console.time` para o profiling
- [`console_error_panic_hook`](https://github.com/rustwasm/console_error_panic_hook): panics legíveis no console
- [`wee_alloc`](https://github.com/rustwasm/wee_alloc) (opcional, feature `wee_alloc`): alocador otimizado para binários menores

## Licença

Herdada do template original: [MIT](LICENSE_MIT) ou [Apache 2.0](LICENSE_APACHE), à sua escolha.
