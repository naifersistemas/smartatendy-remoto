# Mudanças do SmartAtendy no RustDesk

Este é o **Remoto** do SmartAtendy: um fork do RustDesk rebatizado, sob a AGPL-3.0 como o original.

- Repositório: `naifersistemas/smartatendy-remoto`, branch **`smartatendy`**, feito a partir da tag **`1.5.3`** do
  `rustdesk/rustdesk` (o remoto `upstream`). O `master` fica como o do original e não é usado.
- Versão: **`1.5.3-sa.2`** (`{versao_original}-sa.{n}`). A versão que o programa informa aos outros RustDesk
  (`--version`, o `Cargo.toml` e o `pubspec.yaml`) continua `1.5.3`: ela entra na negociação entre as pontas, e
  `1.5.3-sa.2` não é um número que o RustDesk entende. A `1.5.3-sa.1` foi a primeira; a `1.5.3-sa.2` muda o
  fabricante nos recursos do Windows (alteração 1).
- Especificação: `docs/fork/fork-rustdesk.md` do repositório `smartatendy` (as alterações 1 a 10 e a pendência
  da senha pela entrada padrão).

## Resumo

| # | Alteração | Arquivos |
|---|---|---|
| 1 | Nome SmartAtendy, executável `smartatendy-remoto.exe` | `src/smartatendy.rs`, `src/common.rs`, `src/lang.rs`, `src/flutter.rs`, `src/flutter_ffi.rs`, `flutter/windows/CMakeLists.txt`, `flutter/windows/runner/Runner.rc` |
| 2 | Ícones e cores | `res/smartatendy.svg` (novo), `res/icon.ico`, `res/tray-icon.ico`, `flutter/windows/runner/resources/app_icon.ico`, `flutter/assets/icon.svg`, `res/*.png`, `res/scalable.svg`, `flutter/lib/common.dart` (`MyTheme`), `flutter/lib/desktop/pages/server_page.dart` |
| 3 | Servidor e chave embutidos na compilação | `src/smartatendy.rs` (`env!`), `src/common.rs` (`load_custom_client`), `.github/workflows/smartatendy.yml` |
| 4 | Sem links do RustDesk, sem verificação de atualização | `src/common.rs` (`do_check_software_update`), `src/smartatendy.rs`, `flutter/lib/desktop/pages/desktop_setting_page.dart`, `flutter/lib/desktop/pages/install_page.dart` |
| 5 | Modo cliente | `src/smartatendy.rs`, `src/core_main.rs`, `src/platform/windows.rs` (`get_install_info_with_subkey`), `.github/workflows/smartatendy.yml` (`modo-cliente.txt`) |
| 6 | Janela de conexão: "SmartAtendy — {técnico} conectado", Encerrar, código 2 | `flutter/lib/desktop/pages/server_page.dart` |
| 7 | Permissões padrão do modo cliente | `src/smartatendy.rs` |
| 8 | Esquema `smartatendy-remoto://` | `src/common.rs` (`get_uri_prefix`), `src/platform/windows.rs`, `src/core_main.rs` |
| 9 | Serviço `SmartAtendyRemoto` | `src/smartatendy.rs` (`NOME_INTERNO`, o `APP_NAME`) |
| 10 | `--sessao-windows N` | `src/smartatendy.rs` (`atender_sessao`), `src/core_main.rs` |
| — | `--password -` (a senha pela entrada padrão) | `src/smartatendy.rs` (`ler_senha_da_entrada`), `src/core_main.rs` |
| — | Construção e release pela tag | `.github/workflows/smartatendy.yml` (novo); 8 workflows do original apagados |

## Como as mudanças estão feitas

- **Mexer o mínimo no núcleo.** O que dá para pôr num lugar só está em `src/smartatendy.rs` (nomes, servidor e
  chave, modo cliente, permissões, `--sessao-windows`, a senha pela entrada padrão). No resto do código, cada
  mudança é uma linha ou poucas, sempre com o comentário **`SmartAtendy (alteração N)`** (ou `SmartAtendy
  (senha pela entrada padrão)`), para achar todas com:

  ```
  git grep -n "SmartAtendy (" -- src flutter .github
  ```

- **Sincronização** (mensal, ou quando sair correção de segurança):
  1. `git fetch upstream tag <nova>` e, no branch `smartatendy`, `git merge <nova>`.
  2. Os conflitos se resolvem com esta lista: em cada arquivo, fica o código novo do original com a mudança daqui
     por cima. Os workflows apagados continuam apagados (`git rm`).
  3. Conferir as opções de linha de comando que o agente usa (`--get-id`, `--password`, `--sessao-windows`,
     `--cm`, `--service`) e os nomes de opção do RustDesk que `src/smartatendy.rs` usa (eles mudam de versão
     para versão).
  4. Subir o `n` de `-sa.{n}` (ou voltar a `1` com a versão nova) em `src/smartatendy.rs` e no workflow.
  5. Build no Actions, checklist de validação do `docs/fork/fork-rustdesk.md` e a tag `{versao}-sa.{n}`, que
     cria a release (abaixo, "Construção").
  6. No `smartatendy`, o pino do Remoto (`agente/instalador/remoto.json`) com a versão, a tag, o nome do `.zip`
     e o SHA-256 do `.sha256` da release.

## Os nomes

| Para quê | Nome | Onde |
|---|---|---|
| O que aparece (telas, textos, títulos) | `SmartAtendy` | `smartatendy::NOME` |
| O nome interno do RustDesk (`APP_NAME`): serviço do Windows, pastas de configuração (`%AppData%\SmartAtendyRemoto`), canais de IPC, chaves do registro | `SmartAtendyRemoto` | `smartatendy::NOME_INTERNO` |
| O executável | `smartatendy-remoto.exe` | `flutter/windows/CMakeLists.txt` |
| O esquema de URI | `smartatendy-remoto://` | `smartatendy::ESQUEMA_URI` |

O nome interno não é `SmartAtendy` de propósito: o RustDesk deriva dele o executável que procura e mata
(`taskkill /IM {APP_NAME}.exe`), a pasta que apaga na desinstalação (`%ProgramFiles%\{APP_NAME}`), o serviço e as
pastas de configuração. Com `SmartAtendy`, ele acertaria o `smartatendy.exe` e a pasta do agente.

## O núcleo: `src/smartatendy.rs` e os ganchos

| Arquivo | Alteração | O que mudou e por quê |
|---|---|---|
| `src/smartatendy.rs` | 1, 3, 4, 5, 7, 9, 10 e a senha | **Novo.** Os nomes; o servidor e a chave da compilação (`env!("RENDEZVOUS_SERVER")` e `env!("RS_PUB_KEY")`: sem eles, ou com um servidor ou a chave do RustDesk, o crate não compila, com a mensagem do motivo); `aplicar()`, que faz o papel do custom.txt do RustDesk (nome interno, servidor e chave fixos, sem atualização, e no modo cliente: bandeja escondida, configurações bloqueadas, só entrada, senha só a definida pelo agente, aprovação só por senha, janela de conexão sempre visível, permissões padrão); `modo_cliente()` (a marca `modo-cliente.txt` ao lado do executável); `instalacao_do_cliente()`; `ler_senha_da_entrada()`; `atender_sessao()`. |
| `src/lib.rs` | — | `pub mod smartatendy;`. |
| `src/common.rs`, `load_custom_client` | 1, 3, 5, 7, 9 | Chama `smartatendy::aplicar()` e não lê o custom.txt (a configuração assinada pela chave do RustDesk). É a função que o original chama no começo de cada processo (`core_main`, `flutter_ffi::initialize`), antes de ler a configuração. |
| `src/common.rs`, `do_check_software_update` | 4 | Volta sem perguntar ao `api.rustdesk.com`: nunca há versão nova do original para oferecer. (O `check_software_update` já não roda num cliente personalizado; este cobre a atualização automática e a manual.) |
| `src/lang.rs`, `translate` | 1 | O "RustDesk" dos textos traduzidos vira `SmartAtendy` (o nome que aparece), e não o nome interno. |
| `src/flutter_ffi.rs`, `main_get_app_name_sync` | 1 | Devolve `SmartAtendy`: é o que o Flutter usa nos títulos e textos. O `main_get_app_name` (o da pasta de instalação) continua o interno. Só muda o corpo da função: a ponte gerada não muda. |
| `src/flutter.rs`, `get_rustdesk_app_name` | 1 | Devolve `SmartAtendy`: o título da janela que o `main.cpp` do Flutter cria e procura (tem de ser o mesmo do Flutter). |
| `src/platform/windows.rs`, `get_install_info_with_subkey` | 5 | No modo cliente, a instalação é a pasta e o executável de agora (a do instalador do agente, `%ProgramFiles%\SmartAtendy\remoto\`), e não `%ProgramFiles%\{APP_NAME}\{APP_NAME}.exe`. Com isso o `is_installed()` do original vale ali, e o `--password` funciona (ele exige instalado e administrador). |
| `src/core_main.rs`, `core_main` | 5 | No modo cliente, sem argumento, com um endereço `smartatendy-remoto://`, com `--connect` e afins ou com `--install`, o processo sai sem abrir janela: não há janela principal nem conexão de saída. Os comandos (`--service`, `--server`, `--cm`, `--get-id`, `--password`, `--sessao-windows`, `--version`) seguem. |
| `src/core_main.rs`, `--sessao-windows N` | 10 | **Novo comando.** Chama `smartatendy::atender_sessao`: confere que quem chama é o SYSTEM, que o serviço `SmartAtendyRemoto` roda, que a troca de sessão está ligada (`share_rdp`, ligada por padrão) e que a sessão N está aberta, e manda ao serviço a mesma mensagem que o RustDesk manda quando o técnico escolhe a sessão na lista (`ipc::connect_to_user_session`, `Data::UserSid`). O serviço reabre o `--server` na sessão N e fica nela enquanto ela existir (`stored_usid` do `run_service`). Sai com 0 (e `Done!`) se mandou; com 1 se não. |
| `src/core_main.rs`, `--password` | senha | `--password -` lê a senha de uma linha da entrada padrão (sem o `\r\n` do fim), e o resto segue igual ao original: código 0 e `Done!`. `--password SENHA` continua como no original. Sem linha na entrada: `No password on standard input!`. |

Sobre a alteração 10: a mudança ficou pequena porque o serviço do RustDesk já sabe trocar de sessão (é o que ele
faz quando o técnico escolhe a sessão na lista, depois de autorizado). O fork só expõe essa troca ao agente, pela
linha de comando, antes de a senha ir para o técnico. Continua uma sessão remota por máquina de cada vez: a troca
reabre o `--server` na sessão nova, o que derruba uma conexão que estivesse aberta.

## Alteração 1: o executável e os recursos do Windows

| Arquivo | O que mudou |
|---|---|
| `flutter/windows/CMakeLists.txt` | `BINARY_NAME` = `smartatendy-remoto`: o build do Flutter já sai como `smartatendy-remoto.exe` (o `librustdesk.dll` ao lado não muda de nome; o `main.cpp` o carrega por esse nome). |
| `flutter/windows/runner/Runner.rc` | As informações do arquivo: `ProductName` SmartAtendy, `FileDescription` SmartAtendy Remoto, `InternalName` e `OriginalFilename` do executável novo, `CompanyName` **Podium Informática** (a razão social, o mesmo fabricante do instalador do agente, o `AppPublisher`; até a `1.5.3-sa.1`, SmartAtendy). O aviso de autoria (`LegalCopyright` da Purslane Tech) fica, com "Modificado para o SmartAtendy (AGPL-3.0)". |

Não mudou: o `[package.metadata.winres]` do `Cargo.toml` (só vale na construção Sciter, com a feature `inline`, que
o fork não usa) e o nome do crate e da biblioteca (`rustdesk`/`librustdesk`), que não aparecem para ninguém e
mexeriam em muitos lugares.

O Remoto do técnico, se instalado pelo próprio instalador do RustDesk (`--install`), é copiado como
`%ProgramFiles%\SmartAtendyRemoto\SmartAtendyRemoto.exe`: o original renomeia o executável para o nome interno
na instalação. O do cliente não passa por isso (quem instala é o instalador do agente).

## Alteração 2: ícones e cores

A marca é a do modelo do agente (`prototipo/modelo-agente.html` do `smartatendy`, a constante `MARCA`: o quadrado
roxo `#6D5DFC` com o balão, o fone e o "certo" verde), guardada como `res/smartatendy.svg`. Os PNG e ICO saem dela,
rasterizada em 1024 px e reduzida.

| Arquivo | O que mudou |
|---|---|
| `res/smartatendy.svg` | **Novo.** A marca, a fonte dos outros (o `.gitignore` do original ignora `*svg`: foi adicionado com `git add -f`). |
| `res/icon.ico` | 16 a 256 px. |
| `flutter/windows/runner/resources/app_icon.ico` | O ícone do executável, 16 a 256 px. |
| `res/tray-icon.ico` | O da bandeja (só aparece no Remoto do técnico), 16 a 48 px. |
| `flutter/assets/icon.svg` | O ícone dentro das telas (`loadIcon`). |
| `res/icon.png`, `res/32x32.png`, `res/64x64.png`, `res/128x128.png`, `res/128x128@2x.png`, `res/scalable.svg` | A mesma marca nos tamanhos do original (Linux e pacotes; não entram no Windows, mas não ficam com o logo do RustDesk). |
| `flutter/lib/common.dart`, `MyTheme` | `accent`, `accent50`, `accent80`, `button` e `idColor` com as cores do SmartAtendy (`#5B4BE6`, a cor de ação do modelo, e `#6D5DFC`, a da marca). |

Ficaram com o logo do RustDesk, fora do Windows: `res/mac-icon.png`, `res/mac-tray-*.png`, `res/logo.svg`,
`res/logo-header.svg`, `res/design.svg`, `res/rustdesk-banner.svg` (macOS, a tela Sciter e o README). Trocar
quando houver o build do técnico para macOS.

## Alteração 4: sem links e textos do site do RustDesk

| Arquivo | O que mudou |
|---|---|
| `src/common.rs`, `do_check_software_update` | A verificação de atualização do original desligada (no núcleo, acima). |
| `src/smartatendy.rs` | `hide-powered-by-me` (o "Powered by RustDesk" com o link) e `hide-help-cards` embutidos; `allow-auto-update` e `enable-check-update` fixos em `N`. |
| `flutter/lib/desktop/pages/desktop_setting_page.dart`, "Sobre" | Sem "Privacy Statement" e "Website" (os dois iam para rustdesk.com); no lugar, "Código-fonte (AGPL-3.0)", com o link do fork. O aviso de autoria (Copyright da Purslane Tech e a licença) fica, como a AGPL pede, no fundo com a cor do SmartAtendy. |
| `flutter/lib/desktop/pages/install_page.dart` | O link do contrato na instalação (a do técnico) vai para a licença no fork, e não para rustdesk.com. |

Ficaram no código, sem aparecer no Remoto do SmartAtendy: o guia do servidor público (`connection_page.dart`, só
com o servidor público, que o fork não usa), os avisos de versão nova (`desktop_home_page.dart`, só com
atualização, que está desligada), os links de documentação do Linux e as telas do celular (fora do build).
Os textos traduzidos que dizem "RustDesk" aparecem como "SmartAtendy" (`src/lang.rs`, alteração 1).

## Alteração 6: a janela de conexão

| Arquivo | O que mudou |
|---|---|
| `flutter/lib/desktop/pages/server_page.dart`, `_CmHeader` | Com o técnico conectado, o título do cartão é **"SmartAtendy — {nome do técnico} conectado"** (o nome é o que o Remoto do técnico manda, o `display-name` dele). O fundo do cartão tem as cores da marca. |
| `flutter/lib/desktop/pages/server_page.dart`, `_CmControlPanel.buildAuthorized` | O botão "Disconnect" virou **Encerrar**. |
| `flutter/lib/desktop/pages/server_page.dart`, `_encerrarPeloCliente` | **Novo.** O Encerrar (e o fechar da janela, que no original também derruba as conexões) fecha as conexões como o original faz ao fechar a janela, espera até 1,5 s o aviso chegar ao serviço e termina o processo com **o código 2** se havia um técnico conectado (com 0 se não). Outro fim da janela (o técnico fechou o Remoto dele e o cliente fechou o aviso de desconectado, a rede caiu) segue o do original, com 0. É o código que o adaptador do agente lê (`SAIDA_ENCERRADA_PELO_CLIENTE = 2`). |
| `flutter/lib/desktop/pages/server_page.dart`, `handleWindowCloseButton` | Fechar a janela pelo X passa por `_encerrarPeloCliente`. |

A janela de conexão continua a do original (o processo `smartatendy-remoto.exe --cm`), aberta pelo `--server` do
serviço na sessão do usuário: o pai dela é o `--server`, que roda como SYSTEM com a mesma imagem e nasceu antes
(`connection.rs`, `start_ipc` → `run_as_user` → `CreateProcessAsUserW`). É o que o adaptador do agente confere.
No modo cliente, a aprovação é só por senha e a janela nunca se esconde (`allow-hide-cm` fixo em `N`).

## Alteração 8: o esquema `smartatendy-remoto://`

O original deriva o esquema do nome do aplicativo em minúsculas (daria `smartatendyremoto://`). Agora vem de
`smartatendy::ESQUEMA_URI`, sempre do mesmo jeito em todos os lugares (o registro e a leitura têm de bater).

| Arquivo | O que mudou |
|---|---|
| `src/common.rs`, `get_uri_prefix` | `smartatendy-remoto://`. É o que o Flutter compara com o endereço recebido (`mainUriPrefixSync`). |
| `src/platform/windows.rs`, `get_after_install` | Registra `HKCR\smartatendy-remoto` (o protocolo, com `URL Protocol`) e `HKCR\.smartatendy-remoto` na instalação do próprio Remoto (a do técnico). |
| `src/platform/windows.rs`, `get_before_uninstall` | Apaga as mesmas chaves na desinstalação. |
| `src/platform/windows.rs`, `get_install_options`, `get_silent_install_options`, `update_install_option` | Leem e gravam as opções de instalação na mesma chave `HKCR\.smartatendy-remoto`. |
| `src/core_main.rs`, `core_main_invoke_new_connection` | A extensão que sai do ID é `.smartatendy-remoto`. |

Os endereços que o Remoto do técnico entende (os do original, com o esquema novo):
`smartatendy-remoto://connection/new/{ID}?password={SENHA}`, `smartatendy-remoto://connect/{ID}?password={SENHA}`
(e `file-transfer`, `terminal`, `view-camera`, `port-forward` no lugar de `connect`) e `smartatendy-remoto://{ID}`.
No cliente, o esquema não é registrado: quem instala o Remoto ali é o instalador do agente (ADR 0031), e o modo
cliente não abre endereços (alteração 5).

## Construção (GitHub Actions)

| Arquivo | O que mudou e por quê |
|---|---|
| `.github/workflows/smartatendy.yml` | **Novo.** O build enxuto do Remoto do cliente: só o Windows x64, a partir do `flutter-build.yml` e do `bridge.yml` do original. Dispara por `workflow_dispatch` e por push no branch `smartatendy`. O primeiro job confere as variáveis do repositório `RENDEZVOUS_SERVER` e `RS_PUB_KEY` (alteração 3) e para com uma mensagem clara se faltarem, se apontarem para o RustDesk ou se a chave não tiver o formato do `id_ed25519.pub`. Gera a ponte Flutter-Rust só para o Flutter 3.24.5, compila, põe a marca do modo cliente (`modo-cliente.txt`, alteração 5) ao lado do executável, confere o `smartatendy-remoto.exe --version` e guarda a pasta por 5 dias. Sem `.msi`, sem empacotador portátil, sem os secrets do RustDesk. A assinatura está preparada e só liga com os secrets `SA_ASSINATURA_PFX` (o `.pfx` em base64) e `SA_ASSINATURA_SENHA`. **Release pela tag (desde a `1.5.3-sa.2`):** o workflow também roda no push da tag da versão do fork (`{versao_original}-sa.{n}`, como `1.5.3-sa.2`; as tags do original, como `1.5.3`, não casam), que só o Leandro cria. O `conferir` confere, antes da compilação, que o `SA_VERSAO` é o `smartatendy::VERSAO` e, na tag, que a tag é essa versão. O último job (`release`, o único com `contents: write`) faz da pasta o `smartatendy-remoto-{versao}-windows-x64.zip` (os arquivos na raiz, sempre o mesmo `.zip` da mesma pasta) e cria a release da tag com ele e o `.sha256` ao lado. A release que já existe não é trocada: com o mesmo pacote, o job passa; com outro, para (a versão nova é a tag seguinte). É desse `.zip` que o CI do agente baixa o Remoto, conferido pelo SHA-256 do pino (`agente/instalador/remoto.json` do `smartatendy`); o artefato do Actions vence, e a release fica. |
| `.github/workflows/ci.yml`, `flutter-ci.yml`, `flutter-nightly.yml`, `flutter-tag.yml`, `fdroid.yml`, `playground.yml`, `clear-cache.yml`, `update-webpki-roots.yml` | **Apagados no branch.** São os workflows do original que disparam sozinhos (push, pull request, tag, agenda ou à mão) e constroem, publicam ou usam os secrets do RustDesk. Nada deles serve ao fork. Na sincronização, continuam apagados. |
| `.github/workflows/flutter-build.yml`, `bridge.yml`, `third-party-RustDeskTempTopMostWindow.yml` | **Mantidos sem mudança.** Só rodam chamados por outro workflow (`workflow_call`), e nenhum workflow do branch os chama; ficam como referência para a sincronização. |

Observação: os workflows agendados rodam a partir do branch padrão do repositório. Enquanto o padrão for o
`master` (o do original), o Actions do fork ainda enxerga os do original lá; por isso o branch padrão passa a
ser o `smartatendy`, ou os do original são desligados na aba Actions.
