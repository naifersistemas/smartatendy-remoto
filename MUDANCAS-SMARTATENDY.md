# Mudanças do SmartAtendy no RustDesk

Este é o **Remoto** do SmartAtendy: um fork do RustDesk rebatizado, sob a AGPL-3.0 como o original.

- Repositório: `naifersistemas/smartatendy-remoto`, branch **`smartatendy`**, feito a partir da tag **`1.5.3`** do
  `rustdesk/rustdesk` (o remoto `upstream`). O `master` fica como o do original e não é usado.
- Versão: **`1.5.3-sa.3`** (`{versao_original}-sa.{n}`). A versão que o programa informa aos outros RustDesk
  (`--version`, o `Cargo.toml` e o `pubspec.yaml`) continua `1.5.3`: ela entra na negociação entre as pontas, e
  `1.5.3-sa.3` não é um número que o RustDesk entende. A `1.5.3-sa.1` foi a primeira; a `1.5.3-sa.2` muda o
  fabricante nos recursos do Windows (alteração 1); a `1.5.3-sa.3` traz o instalador do Remoto para o técnico
  e para o cliente sem o agente (alteração 11). O pino do agente continua na `1.5.3-sa.2` (o Remoto do cliente
  não mudou de comportamento).
- Especificação: `docs/fork/fork-rustdesk.md` do repositório `smartatendy` (as alterações 1 a 11 e a pendência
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
| 11 | O instalador do Remoto (técnico e cliente sem o agente): `smartatendy-remoto-instalador.exe` | `libs/portable/src/main.rs`, `libs/portable/Cargo.toml`, `src/platform/windows.rs` (`install_me`), `flutter/lib/desktop/pages/desktop_home_page.dart` (`buildInstallCard`), `.github/workflows/smartatendy.yml` |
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
     para versão). Para o instalador (alteração 11): que o `install_me` ainda copia a pasta sem renomear e que o
     `rename_exe_cmd` ainda existe, e que o empacotador (`libs/portable`) ainda abre a instalação pelo nome.
  4. Subir o `n` de `-sa.{n}` (ou voltar a `1` com a versão nova) em `src/smartatendy.rs` e no workflow.
  5. Build no Actions, checklist de validação do `docs/fork/fork-rustdesk.md` e a tag `{versao}-sa.{n}`, que
     cria a release (abaixo, "Construção").
  6. No `smartatendy`, o pino do Remoto (`agente/instalador/remoto.json`) com a versão, a tag, o nome do `.zip`
     e o SHA-256 do `.sha256` da release. O instalador do Remoto não tem pino: o painel aponta para o da release
     mais recente.

## Os nomes

| Para quê | Nome | Onde |
|---|---|---|
| O que aparece (telas, textos, títulos) | `SmartAtendy` | `smartatendy::NOME` |
| O nome interno do RustDesk (`APP_NAME`): serviço do Windows, pastas de configuração (`%AppData%\SmartAtendyRemoto`), canais de IPC, chaves do registro | `SmartAtendyRemoto` | `smartatendy::NOME_INTERNO` |
| O executável | `smartatendy-remoto.exe` (o instalado pela instalação do próprio Remoto é o `SmartAtendyRemoto.exe`, alteração 11) | `flutter/windows/CMakeLists.txt` |
| O instalador do Remoto (técnico e cliente sem o agente) | `smartatendy-remoto-instalador.exe` | `libs/portable/src/main.rs`, `.github/workflows/smartatendy.yml` |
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

Não mudou: o `[package.metadata.winres]` do `Cargo.toml` da raiz (só vale na construção Sciter, com a feature
`inline`, que o fork não usa) e o nome do crate e da biblioteca (`rustdesk`/`librustdesk`), que não aparecem para
ninguém e mexeriam em muitos lugares. O do empacotador (`libs/portable/Cargo.toml`) vale para o instalador do
Remoto e mudou na alteração 11.

O Remoto instalado pela instalação do próprio Remoto (`--install`, a do técnico e a do cliente sem o agente) fica
em `%ProgramFiles%\SmartAtendyRemoto\SmartAtendyRemoto.exe`, o nome interno. **Até a `1.5.3-sa.2` isto estava
errado aqui:** o original **não** renomeia o executável na instalação pelo Flutter (o `copy_raw_cmd` só faz o
XCOPY da pasta; no original, `rustdesk.exe` e `RustDesk.exe` são o mesmo arquivo no Windows), e a instalação
terminava apontando para um `SmartAtendyRemoto.exe` que não existia. Quem renomeia, desde a `1.5.3-sa.3`, é o
fork (alteração 11, `install_me`). O do cliente com o agente não passa por isso (quem instala é o instalador do
agente).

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
| `src/smartatendy.rs` | `hide-powered-by-me` (o "Powered by RustDesk" com o link) e `hide-help-cards` embutidos; `allow-auto-update` e `enable-check-update` fixos em `N`. O `hide-help-cards` esconde todos os cartões da tela principal; desde a `1.5.3-sa.3`, menos o de instalar (alteração 11). |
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
| `src/platform/windows.rs`, `get_after_install` | Registra `HKCR\smartatendy-remoto` (o protocolo, com `URL Protocol`) e `HKCR\.smartatendy-remoto` na instalação do próprio Remoto (a do técnico e a do cliente sem o agente, alteração 11). |
| `src/platform/windows.rs`, `get_before_uninstall` | Apaga as mesmas chaves na desinstalação. |
| `src/platform/windows.rs`, `get_install_options`, `get_silent_install_options`, `update_install_option` | Leem e gravam as opções de instalação na mesma chave `HKCR\.smartatendy-remoto`. |
| `src/core_main.rs`, `core_main_invoke_new_connection` | A extensão que sai do ID é `.smartatendy-remoto`. |

Os endereços que o Remoto do técnico entende (os do original, com o esquema novo):
`smartatendy-remoto://connection/new/{ID}?password={SENHA}`, `smartatendy-remoto://connect/{ID}?password={SENHA}`
(e `file-transfer`, `terminal`, `view-camera`, `port-forward` no lugar de `connect`) e `smartatendy-remoto://{ID}`.
No cliente com o agente, o esquema não é registrado: quem instala o Remoto ali é o instalador do agente (ADR 0031),
e o modo cliente não abre endereços (alteração 5). No cliente sem o agente, que instala pelo instalador do Remoto
(alteração 11), o esquema é registrado como no técnico.

## Alteração 11: o instalador do Remoto (o técnico e o cliente sem o agente)

O Remoto do cliente com o agente é a pasta com o `modo-cliente.txt` (alteração 5), que o instalador do agente
leva; ela não muda. Para o PC do técnico (o botão Conectar do painel, `smartatendy-remoto://`) e para o cliente
cujo PC não roda o agente (a máquina cadastrada à mão com `remoto_cliente = smartatendy_remoto`), a release traz
também o **`smartatendy-remoto-instalador.exe`**: um `.exe` só, com a mesma pasta **sem** o `modo-cliente.txt`
(o modo normal, com janela), feito pelo empacotador do original (`libs/portable`). O nome não tem a versão e é
contrato: o painel aponta para
`https://github.com/naifersistemas/smartatendy-remoto/releases/latest/download/smartatendy-remoto-instalador.exe`.

Como instala: dois cliques no `smartatendy-remoto-instalador.exe` → o empacotador mostra a animação de
"Loading..." (a do original, sem marca, `libs/portable/src/res/label.png`), extrai a pasta em
`%LOCALAPPDATA%\smartatendy-remoto\` e abre o Remoto com `--install` → a tela de instalação do original, no
idioma do Windows (em português no Windows em português), com o contrato da licença no fork (alteração 4) → o
botão de instalar → o UAC (do `cmd.exe` do Windows, que roda o script de instalação do original) → o Remoto fica
em `%ProgramFiles%\SmartAtendyRemoto\SmartAtendyRemoto.exe`, com os atalhos (menu Iniciar, área de trabalho se
marcada, "Uninstall SmartAtendyRemoto"), a entrada em Aplicativos (desinstalar), o esquema `smartatendy-remoto://`
(alteração 8), as regras do firewall e o serviço `SmartAtendyRemoto` (alteração 9), iniciado. No fim, abre a
janela do Remoto instalado e o ícone na bandeja.

| Arquivo | O que mudou e por quê |
|---|---|
| `libs/portable/src/main.rs` | O empacotador do original abre a instalação (passa `--install` ao Remoto) quando o nome do arquivo clicado termina em `install.exe`. Agora também quando o nome é o `smartatendy-remoto-instalador.exe` (e a cópia `smartatendy-remoto-instalador (1).exe` que o navegador baixa de novo): `e_o_instalador_do_smartatendy`, com um teste. O `is_setup` do núcleo (`src/common.rs`) não mudou: ele só vê o nome do próprio executável, que aqui é sempre o `smartatendy-remoto.exe` extraído (quem vê o nome do arquivo clicado é o empacotador); no original ele serve ao executável único da construção Sciter, que o fork não usa. |
| `libs/portable/Cargo.toml`, `[package.metadata.winres]` | Os recursos do Windows do instalador (as propriedades do arquivo): `ProductName` SmartAtendy, `FileDescription` SmartAtendy Remoto (instalador), `OriginalFilename` `smartatendy-remoto-instalador.exe`, `CompanyName` Podium Informática e o aviso de autoria com "Modificado para o SmartAtendy (AGPL-3.0)", como no `Runner.rc` (alteração 1). Eram os do RustDesk. O ícone já era o `res/icon.ico` (alteração 2). |
| `src/platform/windows.rs`, `install_me` | Depois do XCOPY da pasta, renomeia o `smartatendy-remoto.exe` copiado para `SmartAtendyRemoto.exe`, com o `rename_exe_cmd` do original, que o `update_me` já usa logo depois do mesmo XCOPY. Sem isso, a instalação copiava a pasta com o `smartatendy-remoto.exe`, mas tudo o que ela monta aponta para `{pasta}\{APP_NAME}.exe` (o `get_install_info_with_subkey`): os atalhos, o desinstalar, o protocolo e o serviço apontavam para um `SmartAtendyRemoto.exe` que não existia (o Windows mostrava "não pode encontrar ...SmartAtendyRemoto.exe", e o serviço não era criado, porque quem o cria é o próprio executável instalado, `--service-control create-service`). Com isso, a instalação, a atualização (`update_me`) e a desinstalação (`taskkill /IM {APP_NAME}.exe` e o `rd` da pasta) tratam o mesmo arquivo. |
| `flutter/lib/desktop/pages/desktop_home_page.dart`, `buildInstallCard` | O cartão de instalar (`install_tip`, com o botão Instalar) aparece mesmo com os cartões de ajuda escondidos (`hide-help-cards`, alteração 4), como o original já fazia com o `install_daemon_tip` do macOS. Ele aparece quando o Remoto roda sem estar instalado e sem o modo cliente (o `smartatendy-remoto.exe` de uma pasta solta, ou o extraído pelo instalador em `%LOCALAPPDATA%\smartatendy-remoto\`). Os outros cartões continuam escondidos. |
| `.github/workflows/smartatendy.yml` | O instalador, conferido e publicado na release (abaixo, "Construção"). |

**Por que o executável instalado é o `SmartAtendyRemoto.exe`, e não o `smartatendy-remoto.exe`.** O RustDesk
deriva do `APP_NAME` o executável que procura, mata e atualiza: `taskkill /IM {APP_NAME}.exe` na instalação, na
desinstalação, na instalação do serviço e na atualização, a lista de processos do `update_me`, e o empacotador
(o `bin_reader.rs` diz que o processo é sempre `<appname>.exe`). Pôr o nome real no caminho do executável
instalado mexeria em todos esses lugares; renomear na cópia é uma linha e faz o que o `update_me` do original já
faz.

**O Remoto do cliente com o agente não muda.** O modo cliente não instala (`disable-installation`; o `--install`
sai sem janela, alteração 5), não tem janela principal (o cartão de instalar não aparece) e não passa pelo
`install_me`. O `.zip` da release é a mesma pasta, no mesmo formato, e o pino do agente continua na `1.5.3-sa.2`.

**O cliente sem o agente aceita com um clique.** É o mesmo instalador, no modo normal: o serviço
`SmartAtendyRemoto` fica instalado e rodando, e a máquina é acessada pelo ID. O painel abre
`smartatendy-remoto://connection/new/{id}` **sem senha** (`docs/painel/api.md` do `smartatendy`). No modo normal,
o `aplicar()` não fixa a aprovação nem a verificação (só o modo cliente fixa `approve-mode = password` e
`use-permanent-password`): vale o padrão do RustDesk, o `approve-mode` vazio, que é "senha e clique"
(`ApproveMode::Both`, `libs/hbb_common/src/password_security.rs`). Numa conexão sem senha, o serviço abre a
janela de conexão com o pedido de aceitar (`src/server/connection.rs`: o ramo `lr.password.is_empty()` chama
`try_start_cm(..., false)`; com `Both` e sem senha válida, o ramo anterior faz o mesmo e avisa o técnico que
espera o aceite), com os botões Aceitar e Recusar do original (a alteração 6 só muda o título e o Encerrar depois
de aceito). A senha temporária do RustDesk continua ligada nesse modo, e as configurações não são bloqueadas: o
cliente pode mudar a aprovação ali.

**Limite conhecido: não no mesmo PC que o agente.** O instalador e o agente usam o mesmo serviço do Windows,
`SmartAtendyRemoto` (o `APP_NAME`). Instalar pelo instalador num PC com o agente para e apaga o serviço do agente
e o recria apontando para `%ProgramFiles%\SmartAtendyRemoto\`; desinstalar apaga o serviço. Os PCs do suporte não
têm o agente; no cliente sem o agente que passar a ter o agente, desinstalar o Remoto antes. Resolver (outro nome
interno para o Remoto instalado, ou o instalador recusar quando houver o agente) fica para depois.

## Construção (GitHub Actions)

| Arquivo | O que mudou e por quê |
|---|---|
| `.github/workflows/smartatendy.yml` | **Novo.** O build enxuto do Remoto do cliente: só o Windows x64, a partir do `flutter-build.yml` e do `bridge.yml` do original. Dispara por `workflow_dispatch` e por push no branch `smartatendy`. O primeiro job confere as variáveis do repositório `RENDEZVOUS_SERVER` e `RS_PUB_KEY` (alteração 3) e para com uma mensagem clara se faltarem, se apontarem para o RustDesk ou se a chave não tiver o formato do `id_ed25519.pub`. Gera a ponte Flutter-Rust só para o Flutter 3.24.5, compila, põe a marca do modo cliente (`modo-cliente.txt`, alteração 5) ao lado do executável, confere o `smartatendy-remoto.exe --version` e guarda a pasta por 5 dias. Sem `.msi`, sem os secrets do RustDesk. **O instalador (desde a `1.5.3-sa.3`, alteração 11):** depois de guardar a pasta, o mesmo job copia a pasta sem o `modo-cliente.txt`, roda o `libs/portable/generate.py` como o "Build self-extracted executable" do `flutter-build.yml` (com o `dpiAware` tirado do manifesto antes, como lá) e renomeia o `rustdesk-portable-packer.exe` que sai para `smartatendy-remoto-instalador.exe`; o passo seguinte lê o `data.bin` que o empacotador embute e confere que ele leva os mesmos arquivos da pasta do cliente (o MD5 de cada um), sem o `modo-cliente.txt`, e abre o `smartatendy-remoto.exe`; o instalador é assinado se houver o certificado e guardado como o artefato `smartatendy-remoto-instalador-{versao}`. A assinatura está preparada e só liga com os secrets `SA_ASSINATURA_PFX` (o `.pfx` em base64) e `SA_ASSINATURA_SENHA`. **Release pela tag (desde a `1.5.3-sa.2`):** o workflow também roda no push da tag da versão do fork (`{versao_original}-sa.{n}`, como `1.5.3-sa.2`; as tags do original, como `1.5.3`, não casam), que só o Leandro cria. O `conferir` confere, antes da compilação, que o `SA_VERSAO` é o `smartatendy::VERSAO` e, na tag, que a tag é essa versão. O último job (`release`, o único com `contents: write`) faz da pasta o `smartatendy-remoto-{versao}-windows-x64.zip` (os arquivos na raiz, sempre o mesmo `.zip` da mesma pasta) e cria a release da tag com ele e o `.sha256` ao lado; desde a `1.5.3-sa.3`, também com o `smartatendy-remoto-instalador.exe` (o job confere que o artefato tem só ele) e o `smartatendy-remoto-instalador.exe.sha256`, e marca a release como a mais recente (`--latest`), de onde sai o `releases/latest/download/smartatendy-remoto-instalador.exe` do painel. A release que já existe não é trocada: com o mesmo pacote e o mesmo instalador, o job passa; com outro, para (a versão nova é a tag seguinte). É desse `.zip` que o CI do agente baixa o Remoto, conferido pelo SHA-256 do pino (`agente/instalador/remoto.json` do `smartatendy`); o artefato do Actions vence, e a release fica. |
| `.github/workflows/ci.yml`, `flutter-ci.yml`, `flutter-nightly.yml`, `flutter-tag.yml`, `fdroid.yml`, `playground.yml`, `clear-cache.yml`, `update-webpki-roots.yml` | **Apagados no branch.** São os workflows do original que disparam sozinhos (push, pull request, tag, agenda ou à mão) e constroem, publicam ou usam os secrets do RustDesk. Nada deles serve ao fork. Na sincronização, continuam apagados. |
| `.github/workflows/flutter-build.yml`, `bridge.yml`, `third-party-RustDeskTempTopMostWindow.yml` | **Mantidos sem mudança.** Só rodam chamados por outro workflow (`workflow_call`), e nenhum workflow do branch os chama; ficam como referência para a sincronização. |

Observação: os workflows agendados rodam a partir do branch padrão do repositório. Enquanto o padrão for o
`master` (o do original), o Actions do fork ainda enxerga os do original lá; por isso o branch padrão passa a
ser o `smartatendy`, ou os do original são desligados na aba Actions.
