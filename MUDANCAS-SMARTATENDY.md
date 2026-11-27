# Mudanças do SmartAtendy no RustDesk

Este é o **Remoto** do SmartAtendy: um fork do RustDesk rebatizado, sob a AGPL-3.0 como o original.

- Repositório: `naifersistemas/smartatendy-remoto`, branch **`smartatendy`**, feito a partir da tag **`1.5.3`** do
  `rustdesk/rustdesk` (o remoto `upstream`). O `master` fica como o do original e não é usado.
- Versão: **`1.5.3-sa.1`** (`{versao_original}-sa.{n}`). A versão que o programa informa aos outros RustDesk
  (`--version`, o `Cargo.toml` e o `pubspec.yaml`) continua `1.5.3`: ela entra na negociação entre as pontas, e
  `1.5.3-sa.1` não é um número que o RustDesk entende.
- Especificação: `docs/fork/fork-rustdesk.md` do repositório `smartatendy` (as alterações 1 a 10 e a pendência
  da senha pela entrada padrão).

## Como as mudanças estão feitas

- **Mexer o mínimo no núcleo.** O que dá para pôr num lugar só está em `src/smartatendy.rs` (nomes, servidor e
  chave, modo cliente, permissões, `--sessao-windows`, a senha pela entrada padrão). No resto do código, cada
  mudança é uma linha ou poucas, sempre com o comentário **`SmartAtendy (alteração N)`** (ou `SmartAtendy
  (senha pela entrada padrão)`), para achar todas com:

  ```
  git grep -n "SmartAtendy (" -- src flutter libs res build.rs Cargo.toml
  ```

- **Sincronização** (mensal, ou quando sair correção de segurança):
  1. `git fetch upstream tag <nova>` e, no branch `smartatendy`, `git merge <nova>`.
  2. Os conflitos se resolvem com esta lista: em cada arquivo, fica o código novo do original com a mudança daqui
     por cima. Os workflows apagados continuam apagados (`git rm`).
  3. Conferir as opções de linha de comando que o agente usa (`--get-id`, `--password`, `--sessao-windows`,
     `--cm`, `--service`) e os nomes de opção do RustDesk que `src/smartatendy.rs` usa (eles mudam de versão
     para versão).
  4. Subir o `n` de `-sa.{n}` (ou voltar a `1` com a versão nova) em `src/smartatendy.rs` e no workflow.
  5. Build no Actions, checklist de validação do `docs/fork/fork-rustdesk.md` e a tag `{versao}-sa.{n}`.

## Construção (GitHub Actions)

| Arquivo | O que mudou e por quê |
|---|---|
| `.github/workflows/smartatendy.yml` | **Novo.** O build enxuto do Remoto do cliente: só o Windows x64, a partir do `flutter-build.yml` e do `bridge.yml` do original. Dispara por `workflow_dispatch` e por push no branch `smartatendy`. O primeiro job confere as variáveis do repositório `RENDEZVOUS_SERVER` e `RS_PUB_KEY` (alteração 3) e para com uma mensagem clara se faltarem, se apontarem para o RustDesk ou se a chave não tiver o formato do `id_ed25519.pub`. Gera a ponte Flutter-Rust só para o Flutter 3.24.5, compila, põe a marca do modo cliente (`modo-cliente.txt`, alteração 5) ao lado do executável, confere o `smartatendy-remoto.exe --version` e guarda a pasta por 5 dias. Sem `.msi`, sem empacotador portátil, sem publicação, sem os secrets do RustDesk. A assinatura está preparada e só liga com os secrets `SA_ASSINATURA_PFX` (o `.pfx` em base64) e `SA_ASSINATURA_SENHA`. |
| `.github/workflows/ci.yml`, `flutter-ci.yml`, `flutter-nightly.yml`, `flutter-tag.yml`, `fdroid.yml`, `playground.yml`, `clear-cache.yml`, `update-webpki-roots.yml` | **Apagados no branch.** São os workflows do original que disparam sozinhos (push, pull request, tag, agenda ou à mão) e constroem, publicam ou usam os secrets do RustDesk. Nada deles serve ao fork. Na sincronização, continuam apagados. |
| `.github/workflows/flutter-build.yml`, `bridge.yml`, `third-party-RustDeskTempTopMostWindow.yml` | **Mantidos sem mudança.** Só rodam chamados por outro workflow (`workflow_call`), e nenhum workflow do branch os chama; ficam como referência para a sincronização. |

Observação: os workflows agendados rodam a partir do branch padrão do repositório. Enquanto o padrão for o
`master` (o do original), o Actions do fork ainda enxerga os do original lá; por isso o branch padrão passa a
ser o `smartatendy`, ou os do original são desligados na aba Actions.
