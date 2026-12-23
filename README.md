<a id="readme-top"></a>

[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![Release][release-shield]][release-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/Nadizin/CobaltDrop">
    <img src="assets/logo.png" alt="Logo Cobalt Drop" width="80" height="80">
  </a>

  <h3 align="center">Cobalt Drop</h3>

  <p align="center">
    Aplicativo desktop leve para baixar vídeos, áudios, galerias e fluxos capturados direto da rede.
    <br />
    <br />
    <a href="https://github.com/Nadizin/CobaltDrop/releases/latest"><strong>Baixar Release »</strong></a>
    <br />
    <br />
    <a href="https://github.com/Nadizin/CobaltDrop/issues/new?labels=bug">Reportar Bug</a>
    &middot;
    <a href="https://github.com/Nadizin/CobaltDrop/issues/new?labels=enhancement">Sugerir Melhoria</a>
  </p>
</div>

<p align="center">
  <img src="assets/screenshot.png" alt="Janela do Cobalt Drop na tela de Captura de Rede" width="900">
</p>

<details>
  <summary>Índice</summary>
  <ol>
    <li>
      <a href="#sobre-o-projeto">Sobre o Projeto</a>
      <ul>
        <li><a href="#feito-com">Feito Com</a></li>
      </ul>
    </li>
    <li>
      <a href="#comecando">Começando</a>
      <ul>
        <li><a href="#download">Download</a></li>
        <li><a href="#pre-requisitos">Pré-requisitos</a></li>
        <li><a href="#instalacao">Instalação</a></li>
      </ul>
    </li>
    <li><a href="#uso">Uso</a></li>
    <li><a href="#estrutura-do-projeto">Estrutura do Projeto</a></li>
    <li><a href="#licenca">Licença</a></li>
    <li><a href="#contato">Contato</a></li>
  </ol>
</details>

## Sobre o Projeto

O Cobalt Drop é um fork enxuto do [tonhowtf/omniget](https://github.com/tonhowtf/omniget) focado apenas em baixar mídia. Tudo o que pesava ou fugia desse objetivo saiu do código, como cliente de torrent, cliente do Telegram, servidor de IA/MCP, utilitários de terceiros, site helpers e o atualizador automático embutido.

Por baixo da interface ele combina o `yt-dlp` (com suporte a mais de mil sites), o `FFmpeg`/`ffprobe` para juntar e converter faixas, o `gallery-dl` para galerias de imagens e downloads diretos via HTTP/FTP (com `aria2` no Windows). Quando um link depende de login ou de um player mais chato, a aba de Captura de Rede e a extensão de navegador ajudam a pegar o fluxo real da página.

O aplicativo abre por padrão em português do Brasil, com inglês como segunda opção nas configurações. O visual padrão usa o tema AMOLED em preto e branco, com mais cinco temas disponíveis no menu de configurações. Os downloads do X/Twitter usam transferência sequencial para evitar arquivo corrompido durante o salvamento.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

### Feito Com

* [![Tauri][Tauri-badge]][Tauri-url]
* [![Rust][Rust-badge]][Rust-url]
* [![SvelteKit][Svelte-badge]][Svelte-url]
* [![TypeScript][TS-badge]][TS-url]
* [![Vite][Vite-badge]][Vite-url]
* [![yt-dlp][Ytdlp-badge]][Ytdlp-url]
* [![FFmpeg][FFmpeg-badge]][FFmpeg-url]

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Começando

Se você quer apenas usar o programa, baixe os arquivos prontos na página de releases. Para compilar a partir do código-fonte, siga os passos abaixo.

### Download

As versões compiladas ficam em [Releases](https://github.com/Nadizin/CobaltDrop/releases/latest):

* `Cobalt-Drop_<versão>_x64-setup.exe` para instalar normalmente no Windows
* `Cobalt-Drop_<versão>_x64-portable.exe` para usar no Windows sem instalar, salvando os dados em `data/` ao lado do executável
* `Cobalt-Drop_<versão>_amd64.AppImage` para rodar em Linux 64 bits

### Pré-requisitos

* Node.js `^22.17.0` ou `>=24.0.0`
* Rust e Cargo instalados via [rustup](https://rustup.rs/)
* Dependências de WebView do sistema exigidas pelo [Tauri 2](https://v2.tauri.app/start/prerequisites/)
* Utilitários opcionais no `PATH` (ou gerenciados pelo próprio app): `yt-dlp`, `ffmpeg`, `ffprobe`, `gallery-dl` e, no Windows, `aria2`

### Instalação

1. Clone o repositório:
   ```sh
   git clone https://github.com/Nadizin/CobaltDrop.git
   cd CobaltDrop
   ```
2. Instale as dependências JavaScript:
   ```sh
   npm install
   ```
3. Sincronize a extensão do Firefox a partir dos arquivos do Chrome:
   ```sh
   npm run extension:sync
   ```
4. Para rodar em modo de desenvolvimento:
   ```sh
   npm run tauri dev
   ```
5. Para gerar o executável em modo release sem instalador:
   ```sh
   npx tauri build --no-bundle
   ```
   No Windows, o binário fica em `src-tauri/target/release/cobaltdrop.exe`.

Para validar tipos, testes do frontend e testes em Rust:

```sh
npm run check
npm test
cargo test --workspace --manifest-path src-tauri/Cargo.toml
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Uso

Cole qualquer link compatível na tela inicial para escolher qualidade, formato de áudio ou legenda e mandar para a fila. A aba de Downloads mostra o progresso, a fila ativa e o histórico recente.

Em páginas que exigem sessão autenticada ou escondem o endereço do vídeo em playlists HLS/DASH, abra a aba Captura de Rede (`/global`) ou carregue a extensão local no navegador. No Chrome e em derivados baseados em Chromium, aponte para `browser-extension/chrome/`. No Firefox, rode `npm run extension:sync` e carregue `browser-extension/firefox/`.

Nas Configurações, o cabeçalho fixo traz abas horizontais e busca rápida com `Ctrl+F`. Ali você troca o idioma (PT-BR ou inglês), escolhe entre o tema AMOLED e as outras cinco paletas, ajusta pasta padrão, cookies e regras automáticas.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Estrutura do Projeto

```text
├── assets/               # Logo, captura de tela e arte usada na geração de ícones
├── browser-extension/    # Extensão para Chrome e Firefox (+ script sync.mjs)
├── scripts/              # Scripts auxiliares de checagem e empacotamento
├── src/
│   ├── components/       # Interface reutilizável, marca, menus e configurações
│   ├── lib/              # Stores, i18n, temas, utilitários e integração Tauri
│   └── routes/           # Páginas: início, (downloader)/ e (system)/
├── src-tauri/
│   ├── icons/            # Ícones gerados para desktop e empacotamento
│   ├── omniget-core/     # Motor em Rust com extratores nativos e utilitários
│   └── src/              # Comandos Tauri, fila, ponte local, bandeja e atalhos
└── static/               # Fontes, ícones, marcas e favicon
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Licença

Distribuído sob a licença GPL-3.0. Consulte [LICENSE](LICENSE) para o texto completo e [THIRD_PARTY.md](THIRD_PARTY.md) para créditos e licenças de dependências externas.

Este projeto deriva do [tonhowtf/omniget](https://github.com/tonhowtf/omniget), mantido aqui em versão reduzida e adaptada para uso focado em download de mídia.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Contato

GitHub: [@Nadizin](https://github.com/Nadizin)

Repositório: [https://github.com/Nadizin/CobaltDrop](https://github.com/Nadizin/CobaltDrop)

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[stars-shield]: https://img.shields.io/github/stars/Nadizin/CobaltDrop.svg?style=for-the-badge&color=000000
[stars-url]: https://github.com/Nadizin/CobaltDrop/stargazers
[issues-shield]: https://img.shields.io/github/issues/Nadizin/CobaltDrop.svg?style=for-the-badge&color=000000
[issues-url]: https://github.com/Nadizin/CobaltDrop/issues
[release-shield]: https://img.shields.io/github/v/release/Nadizin/CobaltDrop.svg?style=for-the-badge&color=000000
[release-url]: https://github.com/Nadizin/CobaltDrop/releases/latest
[license-shield]: https://img.shields.io/github/license/Nadizin/CobaltDrop.svg?style=for-the-badge&color=000000
[license-url]: https://github.com/Nadizin/CobaltDrop/blob/main/LICENSE
[Tauri-badge]: https://img.shields.io/badge/Tauri_2-000000?style=for-the-badge&logo=tauri&logoColor=white
[Tauri-url]: https://v2.tauri.app/
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
[Svelte-badge]: https://img.shields.io/badge/Svelte_5_%2F_SvelteKit-000000?style=for-the-badge&logo=svelte&logoColor=white
[Svelte-url]: https://svelte.dev/
[TS-badge]: https://img.shields.io/badge/TypeScript-000000?style=for-the-badge&logo=typescript&logoColor=white
[TS-url]: https://www.typescriptlang.org/
[Vite-badge]: https://img.shields.io/badge/Vite-000000?style=for-the-badge&logo=vite&logoColor=white
[Vite-url]: https://vite.dev/
[Ytdlp-badge]: https://img.shields.io/badge/yt--dlp-000000?style=for-the-badge&logo=youtube&logoColor=white
[Ytdlp-url]: https://github.com/yt-dlp/yt-dlp
[FFmpeg-badge]: https://img.shields.io/badge/FFmpeg-000000?style=for-the-badge&logo=ffmpeg&logoColor=white
[FFmpeg-url]: https://ffmpeg.org/
