<!-- =============================================================================
EH3D-ROUTEPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-ROUTEPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-ROUTEPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### Uma reimplementação multiplataforma em Rust do fluxo de fresagem do clássico software DOS das máquinas Bungard CCD, a partir de ficheiros de traçado HP-GL, com uma interface em modo de texto semelhante à original, em oito línguas

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** um programa em Rust com interface de texto de 80x25 que lê ficheiros de traçado HP-GL `.PLT`, a tabela de ferramentas e a configuração da máquina, planeia trajetórias de fresagem de várias passagens (avanço rápido, penetração, corte, elevação) e executa-as **contra um simulador** (por omissão) ou, quando o ficheiro da máquina o indica, **numa máquina real** pela porta série do computador, um adaptador USB-série ou o EH3D-NODE-BUNGARD. 250 testes correm num computador. O protocolo série que partilha com o EH3D-DRILLPRO foi experimentado numa Bungard CCD MTC real (a referência dos três eixos e os movimentos de cada eixo); **também já foi executado um trabalho de fresagem completo numa máquina Bungard CCD**. O fuso, o aspirador, a troca de ferramenta e os passos por milímetro (só confrontados com a configuração do original) não são declarados como experimentados, nem qualquer outra coisa. Por predefinição, aparecem os ecrãs clássicos do programa MS-DOS, verificados célula a célula com o original; `--modern` inicia a interface de menus. Funcionam com teclado e rato, a janela pode ser maximizada (o ecrã ajusta-se de 640x400 a 1080p e mais), os ficheiros de configuração e de ferramentas editam-se e gravam-se nos diálogos, e o botão Sobre indica as máquinas Bungard CCD e CCD/2 (MTC e ATC suportadas). Uma versão de consola (`routepro-console`) desenha os mesmos ecrãs num terminal, com teclado e rato e sem sistema de janelas (SSH, consola de texto, um PC antigo). Os pacotes de cada versão incluem a configuração básica, explicada linha a linha, e uma pasta `examples` desde um quadrado até cem mil pontos. Nos modelos ATC um trabalho de fresagem tira as ferramentas da barra do ficheiro da máquina e troca-as sozinho; segue o plano e o simulador e não foi experimentado numa máquina real.

---

> **Estado de segurança (safety) e de segurança informática:** este programa não é um sistema de segurança. Com uma ligação real (`connection` no ficheiro da máquina) **Iniciar move a máquina**: retire a ferramenta, mantenha uma mão no interruptor da máquina e tenha pronta a tecla `Esc` (duas vezes nos ecrãs clássicos com um trabalho em curso: a primeira apenas o põe em pausa no fim do percurso). Pára o trabalho e desliga os drivers dos motores: de imediato numa porta série, enquanto com um adaptador USB ou um nó a parte já entregue de um movimento ainda é executada, o que podem ser vários segundos de corte. Os fins de curso são vigiados pela própria unidade de controlo da máquina (pára o eixo no seu fim de curso por si só); este software não tem paragem de emergência própria, e bytes de passo ou velocidades errados podem levar a ferramenta contra a peça ou a mesa ou fazer os motores perderem passos. A camada de protocolo recusa-se a mover o que quer que seja até ser armada, e o programa arma-a assim que se liga: uma ligação real no ficheiro da máquina é a declaração do operador de que a máquina está pronta. O protocolo assenta na gravação do programa original num emulador (os testes golden); numa máquina real, só se declaram experimentados a referência, os movimentos de cada eixo e um trabalho de fresagem completo. O projeto é independente: não é fabricado, apoiado nem suportado pela Bungard Elektronik, e os nomes de produtos aparecem apenas para dizer com que formatos de ficheiro e máquinas deve funcionar.

## 📋 Num relance

| | |
|---|---|
| Versão | `0.3.5` |
| Maturidade | Estrutura inicial |
| Testes | 250 |
| Tecnologias | Rust |
| Em hardware real | Sim, numa Bungard CCD MTC: a referência, os movimentos de cada eixo e um trabalho completo. Fuso, aspirador, troca de ferramenta e passos por milímetro não são declarados como experimentados. Sem ficheiro da máquina corre no simulador |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Software | 🟡 | Um programa Rust com ecrã de texto de 80x25 lê ficheiros de traçado HP-GL, a tabela de ferramentas e o ficheiro da máquina, planeia trajetos de fresagem de várias passagens e executa-os num simulador, ou numa máquina real se o ficheiro da máquina o indicar; precisa da pasta do EH3D-DRILLPRO ao lado. |
| Testes | 🟡 | Passam 250 testes (`cargo test --workspace`): o leitor de HP-GL, o planeamento de trajetos e os ecrãs nas oito línguas; o protocolo é coberto pelos testes do EH3D-DRILLPRO. |
| Leitor de HP-GL | 🟡 | Só se entendem `IN`, `SP`, `PU`, `PD`, `PA` e `PR`; qualquer outro comando é contado e ignorado, nunca é fatal. Experimentado só com pequenos ficheiros de exemplo escritos para os testes. |
| Planeamento de trajetos | 🟡 | Cada trajeto torna-se, em cada passagem, um movimento rápido, uma penetração, o corte e uma elevação, com a profundidade repartida por igual e a ferramenta a terminar sempre à superfície; verificado só em testes e no simulador. |
| Hardware real | 🟠 | O protocolo série que partilha com o EH3D-DRILLPRO foi experimentado numa Bungard CCD MTC (o movimento de referência e os movimentos de cada eixo), e já foi executado um trabalho de fresagem completo numa máquina Bungard CCD. O fuso, o aspirador, a troca de ferramenta, os passos por milímetro e qualquer outra coisa não são declarados como experimentados. |
| Segurança de utilização | 🟡 | `Esc` (duas vezes nos ecrãs clássicos) pára o trabalho e desliga os drivers dos motores, numa fração de segundo numa porta série e após até vários segundos de corte com um adaptador USB ou um nó, e a própria unidade de controlo da máquina vigia os fins de curso; o software não tem paragem de emergência própria. |
| Ligação ao servidor | 🟠 | Com `connection = server` o programa envia o trabalho ao EH3D-SERVER e acompanha o progresso; este caminho só foi exercitado contra o simulador. |
| Pacotes prontos a usar | 🟡 | A primeira versão publicada traz pacotes para Windows, Linux e macOS (Apple silicon e Intel), cada um com o seu SHA-256, construídos pelo fluxo de publicação. |
| Documentação | 🟡 | README em oito idiomas e as notas do protocolo com o que ainda é hipótese; o guia do ficheiro da máquina está no EH3D-DRILLPRO. |

## 🎯 Visão geral

* Os **leitores de ficheiros**: ficheiros de traçado HP-GL `.PLT` (`IN`, `SP`, `PU`, `PD`, `PA`, `PR`; qualquer outro comando é contado e ignorado, nunca é fatal), a tabela de ferramentas `ROUTEPRO.RTD` (profundidade, passagens, avanços em XY e Z, velocidade do fuso) e a configuração da máquina `ROUTEPRO.RCF`.
* O **planeador de trajetos**: cada trajeto torna-se um movimento rápido até ao início e, em cada passagem, uma penetração, o corte ao longo do trajeto e uma elevação; a profundidade reparte-se por igual pelas passagens e a ferramenta termina sempre à superfície.
* A **interface**: um ecrã em modo de texto de 80x25 com cores CGA, menus, uma caixa de diálogo de ficheiros e uma vista vetorial dos furos, mostrada numa janela. Fala inglês, espanhol, italiano, alemão, francês, português, chinês e japonês: escolha o idioma no menu ou arranque com `--lang`.
* O **protocolo da máquina** (`protocol/`, crate `eh3d-routepro-protocol`): reexporta a biblioteca de protocolo do EH3D-DRILLPRO (transporte de bytes, planeamento de movimento, barreira de segurança) e acrescenta o plano de fresagem.
* O **simulador**: o trabalho completo corre até ao fim sem hardware; os testes usam-no.
* As **máquinas**: as que têm uma unidade de controlo por porta série que usava o software MS-DOS 4.6: Bungard CCD MTC e CCD/2 MTC (troca de ferramenta manual; a CCD/2 tem a mesa mais pequena de 325 x 270 mm). O tamanho da mesa e as restantes constantes vêm do ficheiro de configuração da máquina. Só foi experimentado numa CCD MTC, e as saídas do eixo-árvore (broca) e da ativação do aspirador ainda não foram experimentadas. Os dois modelos ATC (CCD ATC e CCD/2 ATC, troca automática) também estão cobertos, através da barra do trocador de ferramenta do ficheiro da máquina; as trocas de ferramenta seguem uma gravação do original e não foram experimentadas numa máquina real. Os modelos XL e as máquinas posteriores têm unidade de controlo e software modernos próprios e não estão abrangidos.
* O **ficheiro da máquina** (`machine.cfg`, partilhado pelo DRILLPRO e pelo ROUTEPRO): como o trabalho chega à máquina (`demo` simulador, `rs232` a porta série do próprio computador, `usb` um adaptador USB-série ou `node` o EH3D-NODE-BUNGARD pela rede) e, um valor por linha, tudo o que foi afinado numa máquina real: velocidades e rampas de procura, o salto de calibração, os limites dos motores.
* A **referência**: Z sobe até ao fim de curso, depois X e Y, e por fim um salto de calibração suave. A unidade de controlo indica «os três eixos em origem» pela linha RI, que o programa vigia; com a máquina estacionada, salta as procuras, afasta X e Y 10 mm dos fins de curso e procura-os de novo, assim vê-los chegar em direto.
* **Movimento estável**: os movimentos saem como um único fluxo contínuo cujas posições de byte levam o tempo (senão um adaptador USB entrega os bytes em rajadas), um movimento só de Z vai byte a byte, e `Esc` cancela um trabalho e desliga os drivers dos motores (numa fração de segundo numa porta série; com um adaptador USB ou um nó é executado primeiro o troço de movimento já entregue).
* **Um plano no papel, sem máquina** (`routepro-plan FICHEIRO.PLT [--data PASTA] [--lang CÓDIGO]`): calcula o que faria um trabalho com os mesmos trajetos, canetas, armazém e ficheiro da máquina que um início usa, e imprime os trajetos, as canetas, os passos do plano, os trajetos deixados de fora, até onde vai cada eixo, o tempo, as verificações do trabalho e o veredicto face ao curso. Nada é ligado nem enviado. Os planos dos ficheiros de exemplo ficam guardados em `tests/golden/` e um teste compara-os, de modo que uma alteração que mova um passo, um tempo ou uma verificação se note.
* **O projeto da suite (`.eh3d`)** (`src/eh3dfile.rs`): `routepro-plan project info FILE.eh3d` mostra as camadas do trabalho (o ramo `manufacturing/`, um pacote `.eh3dproj`) e os planos guardados no projeto, e termina com o código 1 quando estão desatualizados; `routepro-plan project plan FILE.eh3d [--layer NAME]` planeia cada camada de contorno do trabalho (ou a indicada) e guarda cada plano apenas no ramo `routepro/`, com uma cópia da camada e o conteúdo do ramo de onde veio. A janela e a versão de terminal abrem um ficheiro `.eh3d` com a primeira camada de contorno do seu trabalho, dizem quantas há e quando os planos estão desatualizados, e `Ctrl+S` guarda o plano dessa camada. Não é criado nenhum ficheiro para a máquina. Testado com ficheiros inventados, sem ecrã; nenhuma pessoa o experimentou. Quando guardar um plano removeria uma assinatura do projeto ou do seu ramo, os ecrãs perguntam primeiro, com `Não` como resposta de `Enter`, e sem acordo não escrevem nada. Um projeto que outro programa guardou depois de ter sido aberto ou escrito aqui não é substituído, mesmo que tenha sido guardado enquanto uma pergunta aguardava: os ecrãs dizem-no nas oito línguas e oferecem lê-lo novamente, guardar o plano numa cópia com outro nome ou fechar; `routepro-plan project plan` também o recusa.
* **Códigos de saída** (`src/bin/routepro_plan.rs`): `routepro-plan` termina com `0` quando a execução correu bem, com `1` quando uma verificação não é superada (planos de um projeto desatualizados) ou o trabalho não pôde ser feito (um ficheiro que não existe ou não se consegue ler), e com `2` quando a linha de comandos foi mal utilizada (uma opção ou um comando que não existe, um valor em falta ou inválido); qual verificação falhou diz-se na mensagem, não no código. `--machines` é o comando da linha de comandos partilhada do EH3D-DRILLPRO e tem os seus códigos: `1` quando o ficheiro da máquina não se consegue ler ou o servidor não responde, `2` quando o ficheiro da máquina não tem servidor a que perguntar.
* O **eixo-árvore**: por omissão o da própria unidade de controlo (os seus bits de latch, até 60000 rpm); com `spindle = node` no ficheiro da máquina o trabalho pede-o ao EH3D-NODE-BUNGARD (um variador de frequência nas saídas do nó, qualquer velocidade até ao máximo do nó, parado em qualquer paragem). Com um nó, os programas leem também os LED da máquina, de modo que cada eixo que chega a casa é visto em direto sem ler a linha de home a meio do fluxo.
* A **ligação ao servidor** (`connection = server` no ficheiro da máquina, com `server_address`, `server_token` e `server_machine`): em vez de conduzir ele próprio a máquina, o programa envia o trabalho ao [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER), que o planeia com as constantes da máquina, o executa através do nó da máquina e diz ao programa como vai; o programa mostra o progresso e responde aos diálogos como sempre, `Esc` pára o trabalho no servidor, e fechar o programa não o pára.
* **O que o servidor acrescenta ao ecrã de execução:** um trabalho no servidor mostra, por baixo do progresso, os excessos do fuso que o servidor limitou (quando o interruptor do fuso da máquina está em `warn`; com `reject` o servidor recusa o trabalho e diz porquê) e, se a máquina tiver o nó de uma cabeça de furação, as rotações do fuso e a sua temperatura.
* Os **arquivos de trabalho, a janela Offset e a simulação**: um trabalho pode vir empacotado num arquivo ZIP (a janela Select File entra nele e `routepro JOB.ZIP` carrega o seu primeiro ficheiro de fresagem); a seta junto ao nome do ficheiro lista os padrões `*.PLT`, `*.ZIP` e `*.*`; os botões Load das janelas de ferramentas e de configuração escolhem o ficheiro a carregar; numa máquina real a janela Offset faz o home, segue cada movimento da janela e volta a fazer o home; e o trabalho simulado demora o que a máquina demoraria.
* Os **sons**: `sound_finish` e `sound_tool_change` no ficheiro da máquina são cada um off (o normal), `default` (um tom do programa) ou o caminho de um ficheiro WAV próprio; o primeiro toca quando um trabalho termina sozinho, o segundo quando a máquina pede uma ferramenta.
* Os **desenhos de uma placa**: além do HP-GL, um desenho `.DXF` (linhas, polilinhas com arcos, arcos e círculos) ou a camada de contorno de uma placa Gerber (`.GKO`, `.GM1`, `.GML`, ou um `.GBR` que se declara perfil) carrega-se como trajeto de fresagem; os arcos, círculos e a escala do HP-GL (`AA`, `AR`, `CI`, `SC`, `IP`) são cortados em cordas pelo ângulo de corda da configuração.
* **Um traçado que não se consegue ler por inteiro não é aceite:** uma coordenada que não é um número, ou sem o seu par, recusa o ficheiro com o código, a linha e a coluna; ignorá-la emparelharia as coordenadas seguintes ao contrário e fresaria outro percurso.
* **Várias máquinas e estações**: com `connection = server`, `routepro --machines` lista todas as máquinas do servidor, agrupadas por estação, com o que cada uma faz, o seu trabalho e os trabalhos prontos (o servidor responde por todas de uma vez), e `routepro --machine ID` envia os trabalhos deste programa para essa máquina em vez da do ficheiro de máquina; as máquinas trabalham ao mesmo tempo, um trabalho em cada uma.
* **Um trabalho no servidor**: com `connection = server` o trabalho é enviado, arrancado e seguido com o cliente da suite; o ecrã conta os percursos que o servidor cortou, responde aos seus diálogos e `Esc` pára-o (daqui não se pode pôr em pausa). `--server-status` pergunta ao servidor como está. Desligado enquanto o ficheiro de máquina não o pedir; experimentado apenas contra um servidor simulado.
* **A ligação escolhida na janela Config:** uma lista pendente com as cinco formas de o trabalho chegar à máquina (o simulador, a porta série, um adaptador USB, o nó EH3D e o servidor EH3D) e, por baixo, o que cada uma precisa: uma porta, um endereço e um token, uma máquina do servidor; o que se escolhe é verificado, aplicado com OK e escrito no ficheiro de máquina sem tocar nas outras linhas.
* **Um cursor que pisca:** o cursor de um campo numérico ou de texto que se edita pisca (meio segundo ligado, meio segundo desligado), como nos ecrãs que segue.
* **Pontes no exterior do painel e trabalhos que continuam:** os percursos fechados de um painel são cortados nas suas pontes (quantas por lado, de que largura, onde), a fresa levanta-se aí e as placas ficam unidas até serem partidas; um trabalho pode deixar de fora os percursos já feitos e continuar depois de uma paragem.
* **Uma mesa que não é plana e avisos falados:** com o mapa de alturas da mesa o corte segue a sua altura em pedaços de 10 mm, de modo que a ferramenta mantém a mesma profundidade na placa de uma ponta à outra da mesa (sem mapa nada muda); e o som do fim do trabalho e do pedido de ferramenta pode ser uma voz (`sound_finish = voice:es:f`) da pasta `voices` junto ao programa, como no EH3D-DRILLPRO. Um mapa que subiria ou desceria Z mais do que `level_max_lift_mm` do ficheiro da máquina (2 mm por omissão, de 0,1 a 20) em qualquer ponto dos trajetos é recusado antes de planear o trabalho, indicando o ponto.
* Um trabalho pode ser posto em pausa: para no fim do percurso em curso, com a ferramenta afastada da placa (`P` nos ecrãs de menus, `Esc` nos clássicos, onde `Cont.` continua); `pause_spindle = stop` no ficheiro da máquina para também o fuso. Os trabalhos executados diretamente numa máquina ficam registados em `eh3d-jobs.log`, na pasta de dados (`job_log`, ligado por omissão).
* Com `cutter_mm` no ficheiro da máquina (diâmetro da fresa, desligado por omissão), os contornos fechados são cortados por fora da linha e os recortes por dentro; uma fresa que não cabe, um percurso que se cruza a si próprio ou dois contornos mais próximos do que a fresa fazem recusar o trabalho.
* **Um resumo antes de iniciar e uma simulação em seco:** antes de um trabalho mover uma máquina real, o plano exato é seguido no papel, como a unidade de controlo lê os passos, e uma janela mostra o que o trabalho faz, quanto demora, até onde vai cada eixo e o que parece errado no ficheiro (um trabalho minúsculo ou longe do canto, maior do que a mesa ou esticado por uma escala diferente de 1); o trabalho só começa depois de aceite. Um plano que levaria um eixo além do seu curso é recusado (`dry_run = reject`, por defeito) ou apenas assinalado (`warn`). Regulam-no `confirm_start`, `dry_run_margin_mm`, `sanity_tiny_mm` e `sanity_far_mm` do ficheiro da máquina. A medição e o resumo vêm de `eh3d-summary` em EH3D-COMMON, de modo que todos os programas dizem o mesmo.
* **A demonstração segue o mesmo plano da máquina:** a simulação executa os mesmos elementos que vão para uma máquina real (as referências, o fuso, os diálogos da troca de ferramenta, os cortes à profundidade da tabela de ferramentas e de uma mesa medida), por isso o que mostra é o que a máquina faria. A janela de um trabalho mostra que parte está feita segundo o tempo dos passos, o tempo que falta e os trajetos feitos, que saem de marcas que o próprio plano traz.

### 🆚 O original e esta versão

O original é o programa fechado para MS-DOS da Bungard que fresa com as máquinas CCD. Esta versão foi escrita de novo a partir de gravações do que o original faz (os seus ecrãs, os seus ficheiros e o que envia à unidade de controlo); não tem código do original. O que é igual e o que é diferente:

| Aspeto | Original (MS-DOS) | Esta versão |
|---|---|---|
| Computador | Só um PC com MS-DOS (ou um emulador) | Windows, Linux e macOS, 32 e 64 bits; uma versão de consola para SSH e PCs antigos |
| Ecrãs | Modo de texto 80x25 | Por omissão os mesmos ecrãs clássicos, verificados célula a célula com o original, com rato e uma janela que se ajusta de 640x400 a 1080p e mais; `--modern` oferece uma interface com menus e o EH3D-BUNGARD-GUI uma gráfica |
| Idiomas | O do programa | Oito: inglês, espanhol, italiano, alemão, francês, português, chinês e japonês, que se mudam no menu ou com `--lang` |
| Painéis | Cópias da placa na mesa | Cópias da placa, e o exterior do painel pode ser cortado com pontes (quantas por lado, de que largura e onde) que seguram as placas até serem partidas; um trabalho interrompido a meio pode continuar |
| Ligação à máquina | A porta série do computador para a unidade de controlo | O simulador por omissão; numa máquina real a porta série, um adaptador USB série, o EH3D-NODE-BUNGARD pela rede ou o EH3D-SERVER, escolhido numa lista pendente da janela Config |
| Extras | Nenhum destes | Um simulador que executa um trabalho inteiro, sons para o fim do trabalho e para o pedido de ferramenta, várias máquinas ao mesmo tempo através do servidor, arquivos ZIP de trabalho, contornos DXF e Gerber, um cursor intermitente e um conjunto de testes que corre a cada alteração |
| Código e licença | Fechado, proprietário | Código aberto (GPL-3.0-or-later), escrito em Rust |
| Maturidade | Anos de uso em máquinas reais | Muito mais jovem: o percurso de referência e os movimentos de cada eixo foram experimentados numa Bungard CCD MTC, e já foi executado um trabalho de fresagem completo numa máquina Bungard CCD; fuso, aspirador, troca de ferramenta e passos por milímetro não são declarados como experimentados |
* **Oito línguas:** os ecrãs de texto, os menus e os diálogos falam inglês, espanhol, italiano, alemão, francês, português de Portugal, chinês e japonês, tal como as falhas redigidas pelo próprio programa (o pormenor dado pelo sistema ou pela ligação é mostrado como chega). Um ficheiro de definições que indique `pt-br` ou `fr-ca` é lido como português ou francês; um que indique uma língua que o programa tinha e já não tem arranca em inglês.

## 🧩 Papel no EH3D

O EH3D-ROUTEPRO é o irmão de fresagem do EH3D-DRILLPRO e depende dele por caminho: a pasta `EH3D-DRILLPRO` tem de estar ao lado desta. Reutiliza o protocolo série, o ecrã e o suporte de idiomas. Ainda não depende de nenhum outro repositório EH3D. Os ficheiros da máquina (o de furação, o HP-GL, as tabelas de ferramentas e a configuração da máquina) vêm do crate `eh3d-bungard-formats` do EH3D-COMMON, que também tem de estar ao lado. Os ficheiros de traçado são lidos pelo crate `eh3d-parser-hpgl` do EH3D-CORE-LIBS, que também tem de estar ao lado.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-ROUTEPRO: quem o usa, o que contém e de que depende" width="100%">
</p>

Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã

<p align="center">
  <img src="images/screens/routepro-01-main.png" alt="Ecrã principal do programa clássico" width="80%">
</p>

<p align="center"><em>O ecrã principal do programa clássico de fresagem: a escala, o deslocamento e o recorte, os vetores do traçado e os botões.</em></p>

<p align="center">
  <img src="images/screens/routepro-02-tools.png" alt="Janela dos dados das ferramentas" width="80%">
</p>

<p align="center"><em>Os dados das ferramentas: a profundidade, as passagens, os avanços ao longo do trajeto e de penetração, e a velocidade do fuso de cada ferramenta.</em></p>

<p align="center">
  <img src="images/screens/routepro-03-connection.png" alt="Ligação à máquina, com a lista das formas de lhe chegar" width="80%">
</p>

<p align="center"><em>A ligação à máquina: a forma escolhida na lista pendente e o que precisa (aqui o servidor EH3D).</em></p>

## 🚀 Início rápido

É preciso uma cadeia de ferramentas Rust estável.

```bash
cargo build --release --features gui
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Execute-o com `run.bat` (Windows) ou `./run.sh` (Linux e macOS); ambos compilam primeiro o programa, se for preciso. Os dois precisam de Rust e da pasta irmã `EH3D-DRILLPRO`: `run.bat [FICHEIRO.PLT] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`. `--data` é a pasta com `ROUTEPRO.RTD` e `ROUTEPRO.RCF` (por omissão: `testdata/`) e `--dump` imprime o ecrã como texto simples. Teclas: `Alt` mais a letra realçada abre um menu, as setas movem, `Enter` aceita, `Esc` volta atrás; a barra de menus também se pode clicar. O chinês e o japonês precisam de um tipo de letra CJK entre os do sistema. `--connection FILE` indica outro ficheiro de máquina que não o predefinido (`%APPDATA%\EH3D\machine.cfg` no Windows, `~/.config/eh3d/machine.cfg` nos restantes); sem ficheiro de máquina o programa corre no simulador. `--modern` inicia a interface de menus em vez dos ecrãs clássicos.

## 🧪 Testes

A suite tem 250 testes (`cargo test --workspace`). Verificam o leitor HP-GL, o planeamento de trajetos (passagens, mergulho, corte e elevação), o plano de fresagem do crate do protocolo, os ecrãs clássicos célula a célula e os ecrãs nos oito idiomas. O protocolo que reutiliza (bytes, movimento, barreira de segurança) é testado no EH3D-DRILLPRO. A CI também executa `cargo fmt --check` e `cargo clippy` com os avisos como erros, e `python -I tools/ci_validate.py` verifica o manifesto, as versões, o registo de alterações e os oito README.

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`, e cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). As versões são publicadas no GitHub.

**Pacotes já compilados:** cada versão publicada inclui um pacote para Windows (zip), Linux (tar.gz) e macOS (Apple silicon e Intel, tar.gz) com o programa, a licença e este README, cada um com o seu SHA-256 ao lado. São construídos pelo workflow `Release binaries` deste repositório. Descarregue um a partir da página de Releases; no Linux, a janela precisa de X11 ou Wayland.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-ROUTEPRO" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-ROUTEPRO/
├── src/
│   ├── job.rs                                   os trajetos HP-GL convertidos no trabalho de fresagem
│   ├── app.rs texts.rs                          a aplicação e os seus textos em oito línguas
│   ├── eh3dfile.rs                              projeto .eh3d: entra o trabalho, saem planos
│   ├── bin/                                     routepro, routepro-console e routepro-plan
│   ├── hpgl.rs                                  os ficheiros de traçado que o programa corta e as verificações de um ficheiro antes do corte
│   ├── offset.rs                                o caminho do centro da fresa: um caminho fechado deslocado pelo raio da fresa
│   └── lib.rs                                   a biblioteca: o front end de fresagem HP-GL para a máquina Bungard CCD
├── protocol/src/
│   ├── route.rs                                 passagens, mergulho, corte e elevação de cada trajeto
│   └── lib.rs                                   reexporta o protocolo do EH3D-DRILLPRO
├── tests/                                       leitura de HP-GL, planeamento de trajetos, ecrãs clássicos e ecrãs em todos os idiomas
├── docs/                                        as notas do protocolo, os ecrãs clássicos
├── testdata/                                    pequenos ficheiros de exemplo escritos para os testes
├── config/                                      a configuração básica, explicada linha a linha
├── examples/                                    exemplos, de um quadrado a 100000 pontos
├── tools/                                       verificação de CI, do README e ferramentas de imagens
├── images/                                      faixa, as duas imagens e as capturas de ecrã
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── build.sh build.bat                           scripts de compilação e testes
├── run.sh run.bat                               arrancam o programa
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── Cargo.toml Cargo.lock                        o pacote Rust e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* Já foi executado um trabalho de fresagem completo numa máquina Bungard CCD, e o protocolo série que partilha com o EH3D-DRILLPRO foi experimentado numa Bungard CCD MTC (a referência dos três eixos e os movimentos de cada eixo). O fuso, o aspirador, a troca de ferramenta, os passos por milímetro (só verificados contra a configuração do original) e qualquer outra coisa não são declarados como experimentados.
* Só são entendidos os comandos HP-GL `IN`, `SP`, `PU`, `PD`, `PA` e `PR`; qualquer outro comando é contado e ignorado, nunca é fatal.
* O leitor e o planeador só foram experimentados com pequenos ficheiros de exemplo escritos para os testes.
* O programa precisa da pasta do EH3D-DRILLPRO ao seu lado, porque depende dela por caminho.
* O trocador de ferramenta dos modelos ATC não foi experimentado numa máquina real; os modelos XL não estão cobertos. O chinês e o japonês precisam de um tipo de letra CJK entre os do sistema.

**A seguir**

* Verificar na máquina os passos por milímetro, o fuso, as saídas do aspirador e a troca de ferramenta.
* Experimentar o leitor HP-GL com ficheiros de traçado de placas reais.
* Ler HP-GL com o leitor partilhado do [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS), onde está previsto.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): o irmão de furação; este projeto usa o seu protocolo, o seu ecrã e os seus idiomas
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): os leitores de G-code e Excellon partilhados da suite; o HP-GL está previsto lá
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): o contentor de projeto e os tipos de telemetria de máquina da suite
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): um nó ESP32-S3 (Ethernet ou Wi-Fi) que fica na caixa da máquina, envia os passos pela sua própria porta série com a temporização que um adaptador USB não consegue manter, lê os LED da máquina e comanda o variador do eixo-árvore; tem o seu próprio painel web
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): o centro da família EH3D: recebe os trabalhos deste programa (`connection = server`) e dos outros clientes, e executa-os na máquina através do seu nó

## 📚 Documentação

* [Notas do protocolo](docs/PROTOCOL.md): o que se sabe sobre como a unidade de controlo é comandada (partilhado com o EH3D-DRILLPRO) e o que continua a ser uma hipótese.
* [Ligação e afinação](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/CONNECTION.md): o ficheiro da máquina, as três ligações e cada valor
* [Os ecrãs clássicos](docs/CLASSIC.md): como os ecrãs do programa de MS-DOS são reproduzidos e verificados
* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Avisos de terceiros](docs/THIRD_PARTY_NOTICES): os crates com que o programa é compilado, as suas licenças e os seus avisos de direitos de autor.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.

## 🤝 Contribuir e comunidade

* Antes de uma pull request execute `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `python -I tools/ci_validate.py`: tudo tem de passar. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` com `tools/make_architecture.py` e `tools/make_structure.py`.
* Não descreva como a funcionar numa máquina o que só foi experimentado no simulador.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatórios: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
