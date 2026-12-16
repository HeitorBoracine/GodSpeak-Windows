# 🎙️ GodSpeak Windows

> Ditado por voz para o Windows, no mesmo estilo do GodSpeak do Android: aperte um atalho, fale e o texto aparece em qualquer campo de texto.

| | |
|---|---|
| **Plataforma** | Windows 10/11 |
| **Tecnologias** | Tauri 2 · Rust · React · TypeScript · transcribe-cpp (Whisper, Parakeet e outros) |
| **Versão** | 0.1.4 |
| **Base** | Fork do [Handy](https://github.com/cjpais/Handy) (licença MIT, de CJ Pais) |
| **Atualização** | Automática, pelo próprio app, via GitHub Releases |
| **Status** | Projeto pessoal, em uso |

---

## 📖 Sobre

O **GodSpeak Windows** é um fork do Handy, reorganizado e estendido para ficar igual ao GodSpeak do celular. O README original do Handy está em [README-HANDY.md](README-HANDY.md).

## ✨ Funcionalidades

- **Transcrição neste computador ou na nuvem** (Groq ou qualquer API compatível com a da OpenAI), com modelos locais Whisper, Parakeet e outros.
- **Refinar a transcrição com IA**, com o mesmo prompt de limpeza do Android, usando a mesma conta da transcrição ou uma própria. Pode valer só em alguns programas.
- **Texto:** números como dígitos, remoção de palavras de enchimento, regras de troca, palavras incomuns com correção por parecença, aprendizado com as suas correções e contexto antes e depois do cursor.
- **Histórico** com o botão "criar correção a partir deste texto".
- **Copiar quando não houver campo de texto:** se nenhum campo estiver em foco quando o ditado terminar (área de trabalho, pasta etc.), o texto fica na área de transferência e um aviso rápido aparece.
- **Métodos de colar:** Ctrl+V, Ctrl+Shift+V, Shift+Insert, digitação direta ou só copiar.
- **Atalho de cancelar** (padrão: `Esc`) e sobreposição de gravação.
- **Interface** em português do Brasil e em inglês (os demais idiomas do Handy ainda faltam nas partes novas).

## 🛠️ Tecnologias

- **Backend:** Rust + Tauri 2 (gravação de áudio, VAD, transcrição, colagem e atualização).
- **Frontend:** React + TypeScript + Tailwind CSS, gerenciado com Bun.
- **Reconhecimento de voz:** `transcribe-cpp` (Whisper, Parakeet, Moonshine, SenseVoice etc.), com aceleração por GPU via Vulkan.

## 📁 Estrutura do projeto

```
src/                    # frontend (React + TypeScript), incluindo as traduções em src/i18n/locales
src-tauri/src/          # backend em Rust (áudio, transcrição, colagem, contexto do campo, notificações)
scripts/                # utilitários (por exemplo, scripts/generate_icons.py gera os ícones)
docs/                   # documentação
BUILD.md                # guia de compilação por plataforma
README-HANDY.md         # README original do Handy
```

## 📥 Instalação

Baixe o `GodSpeak_<versão>_x64-setup.exe` da [última release](https://github.com/HeitorBoracine/GodSpeak-Windows/releases/latest) e execute. Se o Windows mostrar "O Windows protegeu seu PC", clique em **Mais informações** e depois em **Executar assim mesmo**.

> A partir da **0.1.4** a chave de assinatura das atualizações mudou. Quem tem a 0.1.3 ou anterior precisa instalar a 0.1.4 manualmente, uma vez; depois disso as atualizações voltam a ser automáticas.

## 🚀 Como executar em desenvolvimento

Veja [BUILD.md](BUILD.md). Em resumo, é preciso Rust, Bun, CMake e o SDK do Vulkan.

```bash
bun install
bun run tauri dev      # desenvolvimento
```

## 📦 Como gerar o instalador

```bash
bun run tauri build
```

O instalador sai em `src-tauri/target/release/bundle/nsis/`.

## ⚙️ Configuração

O build com atualização automática precisa da **chave de assinatura do Tauri**, informada pelas variáveis de ambiente `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. A chave **pública** está em `src-tauri/tauri.conf.json`; a **privada nunca fica no repositório**. Guarde um backup dela e da senha: sem elas, as atualizações automáticas deixam de funcionar.

## 🔄 Atualizações

O app consulta `latest.json` na última release do GitHub e só instala atualizações assinadas com a chave correta.

## 📌 Observações

- O código original do Handy foi mantido sempre que possível, para facilitar trazer melhorias do projeto de origem (remote `upstream`).

## 📜 Licença e créditos

**MIT.** Veja [LICENSE](LICENSE): o código original é de CJ Pais (Handy).

## 👤 Autor

**Heitor Boracine** — [@HeitorBoracine](https://github.com/HeitorBoracine)
