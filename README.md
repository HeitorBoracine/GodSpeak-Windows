# GodSpeak Windows

Ditado por voz para o Windows, no mesmo estilo do app GodSpeak do Android: aperte um atalho, fale e o texto aparece em qualquer campo de texto.

É um fork do [Handy](https://github.com/cjpais/Handy) (licença MIT, de CJ Pais), reorganizado e estendido para ficar igual ao GodSpeak do celular. O README original do Handy está em [README-HANDY.md](README-HANDY.md).

## O que tem

- **Transcrição neste computador ou na nuvem** (Groq ou qualquer API compatível com a da OpenAI), com modelos locais Whisper, Parakeet e outros.
- **Refinar a transcrição com IA**, com o mesmo prompt de limpeza do Android, usando a mesma conta da transcrição ou uma própria. Pode valer só em alguns programas.
- **Texto**: números como dígitos, remoção de palavras de enchimento, regras de troca, palavras incomuns com correção por parecença, aprender com as suas correções e contexto antes e depois do cursor.
- **Histórico** com o botão "criar correção a partir deste texto".
- Se não houver campo de texto em foco, o texto fica na área de transferência.
- Interface em português do Brasil e inglês (os outros idiomas do Handy ainda faltam nas partes novas).

## Como rodar

Veja [BUILD.md](BUILD.md). Em resumo: Rust, Bun, CMake e o SDK do Vulkan.

```
bun install
bun run tauri dev      # desenvolvimento
bun run tauri build    # gera o instalador
```

O build com atualização automática precisa da chave de assinatura do Tauri (`TAURI_SIGNING_PRIVATE_KEY`). A chave pública está em `src-tauri/tauri.conf.json`; a privada **não** fica no repositório.

Os ícones são gerados por `scripts/generate_icons.py`.

## Licença

MIT. Veja [LICENSE](LICENSE): o código original é de CJ Pais (Handy).
