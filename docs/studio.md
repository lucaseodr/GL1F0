# GL1F0 Studio

## Idioma

Abra **Preferências → Idioma** para alternar entre português brasileiro, inglês e espanhol. **Automático** segue o idioma de exibição do Windows e usa inglês como alternativa. O idioma do instalador é independente. Os nomes dos arquivos e dos projetos não mudam.

## Instalação e dados

O instalador pede duas pastas separadas. A primeira recebe o programa, o conversor e o servidor MCP. A segunda guarda `Wallpapers`, `Presets`, preferências, perfis e playlists. Você pode escolher outro disco. Use uma pasta gravável e dedicada para cada uma. O atalho **Pasta de dados** do menu Iniciar abre a segunda pasta.

Ao migrar do ZIP, marque **Copiar projetos e wallpapers de uma versão portátil** e selecione a pasta que contém `Wallpapers`. O instalador copia mídias convertidas, projetos e presets sem substituir arquivos com o mesmo nome. Para conservar também as preferências e playlists da edição portátil, mantenha a pasta de dados padrão `%LOCALAPPDATA%\Glifo` ou copie os arquivos de configuração para o novo destino com o Studio fechado.

Para atualizar, encerre o GL1F0 pela bandeja, feche o cliente MCP e mantenha as pastas anteriores. Escolher uma nova pasta de dados não move os arquivos da antiga. A desinstalação preserva os dados. No ZIP, `Wallpapers` e `Presets` ficam ao lado do executável e as configurações ficam em `%LOCALAPPDATA%\Glifo`.

## Biblioteca

Abra **GL1F0-Studio.exe**. Selecione a tela no topo e clique em uma capa para ver a animação na lateral. Confira o destino, a grade e o limite de FPS antes de aplicar.

![Galeria de cenas e prévia lateral de Órbita](Biblioteca.png)

- Escolha **Espaço**, **Paisagens**, **Abstratos**, **Anime** ou **Meus arquivos** para filtrar as capas. **Tudo** reúne os grupos.
- Pressione **Ctrl+F** e digite parte do nome. A pesquisa aceita nomes sem acentos. **Enter** e **Esc** tiram o foco do campo. O **×** limpa a pesquisa.
- Use a roda do mouse, as setas da galeria ou **Page Up** e **Page Down** para mudar de página. As teclas **1 a 9** selecionam as capas na ordem de leitura.
- **Meus arquivos** mostra os arquivos `.glifo` na pasta `Wallpapers`. Pressione **F5** para atualizar depois de copiar arquivos pelo Explorer. Abrir um item dessa pasta conserva o original.
- **Personalizar** abre a prévia maior com **Reprodução**, **Visual** e **Interação**. Use **Voltar à biblioteca** para voltar à galeria.

## Mídia e enquadramento

Use **Importar mídia** uma vez. A Biblioteca, o Panorama e as Playlists compartilham **Meus arquivos**. O atalho **F5** atualiza a lista. Para voltar às cenas integradas na faixa de miniaturas, clique em **Ver cenas**. Uma nova importação com resultado ASCII idêntico reutiliza o arquivo existente. Arquivos com o mesmo nome e conteúdo diferente ficam separados.

Se uma versão anterior criou cópias numeradas, como `Paisagem (2).glifo`, a galeria mostra uma só capa quando os arquivos são idênticos. Mantenha os arquivos usados por perfis, playlists ou projetos antigos. A pasta `Wallpapers` guarda as referências pelo nome.

Ao escolher uma mídia, use **Enquadramento** na prévia lateral ou em **Reprodução**. Para salvar, clique em **Aplicar na tela** ou **Aplicar panorama**. A opção vale para as mídias daquele destino.

| Modo | Resultado |
| --- | --- |
| Ajustar | Mantém a imagem inteira e a proporção original. Pode deixar margens. É o padrão. |
| Preencher | Cobre a área inteira sem deformar. Recorta as bordas que excedem a tela. |
| Esticar | Ocupa a área inteira sem cortar. Pode alterar as proporções. |

No panorama, o Studio enquadra a mídia uma vez na área virtual antes de dividir a imagem entre os monitores. O enquadramento não remove barras pretas já gravadas dentro do arquivo.

## Panorama entre monitores

![Panorama com Ocean em duas telas Full HD](Panorama.png)

1. No Windows, use o modo **Estender** e ajuste a disposição das telas em **Configurações → Sistema → Tela**. O botão **Panorama** aparece na Biblioteca quando há duas ou mais telas estendidas.
2. Clique em **Panorama** ao lado dos monitores. A primeira prévia usa a seleção atual. Se já houver um perfil panorâmico salvo, o Studio recupera esse perfil. Os contornos, os números das telas e o espaço pontilhado são guias da prévia.
3. Escolha uma cena ou clique em **Meus arquivos** para selecionar uma mídia da Biblioteca. Para eliminar as margens laterais, use **Reprodução → Enquadramento → Preencher**. Em **Visual**, você pode ajustar o zoom e a posição.
4. Use o botão de partículas sob a prévia para ligar ou desligar os rastros que atravessam as telas. Eles seguem o eixo mais longo da área virtual. O relógio, as ondas, a paralaxe e a resposta ao áudio também compartilham a área inteira.
5. Clique em **Aplicar panorama** ou pressione **Enter**. Para retomar as cenas individuais, volte a **Panorama** e clique em **Encerrar panorama**. Se ainda estiver apenas na prévia, **Voltar às telas individuais** sai sem aplicar.

O panorama usa uma cena, um perfil de reprodução e um relógio de animação. As playlists individuais ficam suspensas. Selecionar a aba de uma tela permite preparar outro wallpaper. Aplicar uma cena individual, iniciar uma playlist ou usar **Aplicar em todas** encerra o panorama. **Ctrl+Enter** aplica os rascunhos individuais. **Aplicar em todas** repete a cena completa em cada monitor.

Ative **Restaurar cenas ao abrir** para recuperar o panorama na próxima sessão. Se restar só um monitor, o Studio volta ao modo individual. A posição das telas segue os pixels informados pelo Windows. Espaços entre monitores permanecem fora da imagem visível. Os recortes usam células inteiras e podem deixar uma pequena margem quando a resolução não é múltipla do tamanho do caractere. O limite da área virtual é de 108 milhões de pixels, incluindo os espaços vazios.

## Playlists por monitor

![Aba Playlists com as cenas da coleção e a sequência da Tela 1](Playlists.png)

1. Abra **Playlists** e selecione a tela no topo. Cada monitor tem sua própria lista, com até 64 cenas diferentes.
2. Escolha uma miniatura ou use **Abrir .glifo**, **Mídia + estilo** ou **Importar mídia**. Confira a prévia e clique em **Adicionar à playlist**. Se a cena já estiver na lista, **Ver na playlist** abre a página correspondente.
3. Clique no nome de uma cena para vê-la. As setas mudam a ordem, a estrela marca uma favorita e o **×** retira a cena da lista sem apagar o arquivo. **Só favoritas** limita a reprodução às cenas marcadas. Ao retirar a última estrela, todas voltam a participar.
4. Escolha um modo de reprodução e uma transição. **Corte** muda a cena imediatamente. **Dissolver** substitui os caracteres aos poucos. **Varredura** avança da esquerda para a direita. Os dois efeitos duram 0,6 segundo.
5. Clique em **Iniciar playlist** para aplicar a primeira cena do modo escolhido com os ajustes atuais do monitor. Repita na outra tela se quiser. Você pode fechar o painel e deixar o Studio na bandeja.

| Modo | Como funciona |
| --- | --- |
| Em ordem | Percorre a lista em ciclo. Use **Próxima** para adiantar a troca. |
| Aleatória | Sorteia outra cena a cada troca sempre que há mais de uma disponível. |
| Horário | Clique no horário ao lado do nome, digite quatro números, como `1830`, e pressione **Enter**. **Esc** cancela. Cada cena tem um horário local único. A última do dia continua ativa após a meia-noite até a primeira troca do dia seguinte. |

Os dois primeiros modos têm intervalos de 15 segundos, 1, 5, 15, 30 ou 60 minutos. A pausa manual e a automática suspendem a contagem. No modo **Horário**, retomar a reprodução recupera a cena correspondente à hora atual. As verificações ocorrem a cada meio segundo. Quando uma mídia falta, o app tenta outra entrada válida.

**Espaço** pausa ou retoma o monitor. Na aba Playlists, **Enter** inicia ou para a lista fora da edição de horário. **Parar playlist** mantém o wallpaper atual. Aplicar uma cena pela Biblioteca ou usar **Ctrl+Enter** encerra a rotação nas telas afetadas e preserva as listas.

O Studio salva as listas em `studio-playlists.json` na pasta de dados. A edição básica usa `playlists.json`. Arquivos de mídia ficam na pasta `Wallpapers`. Ao mudar de versão portátil, copie seus arquivos personalizados mantendo os nomes. Em **Preferências**, ative **Restaurar cenas ao abrir** para reiniciar as listas ativas. O modo em ordem recomeça da primeira cena, o aleatório faz novo sorteio e a programação usa a hora local.

## Aplicar wallpapers pela Biblioteca

Em **Biblioteca**, escolha a tela de origem e confira a prévia. Os três painéis usam os mesmos comandos.

- **Aplicar em todas** repete a prévia selecionada nos monitores conectados e substitui os rascunhos das outras telas. Inclui o wallpaper, a reprodução, o visual, os efeitos e o estado do áudio na sessão. Cada tela mantém a resolução e a pausa manual próprias. O app compartilha o arquivo `.glifo` em memória, sem gerar outra cópia na pasta.
- **Aplicar na tela** ou **Enter** altera apenas a tela selecionada.
- **Ctrl+Enter** aplica os rascunhos individuais de todas as telas. Use esse atalho quando quiser manter wallpapers diferentes.

## Interação por monitor

Na **Biblioteca**, escolha a tela, abra **Personalizar → Interação** e mova o ponteiro sobre a prévia. Se a mesma cena já estiver aplicada, o wallpaper também mostrará os ajustes temporariamente. **Aplicar na tela** salva a configuração desse monitor. Perfis antigos começam com os efeitos desligados.

![Prévia de Terra com indicadores ilustrativos e uma onda na posição do cursor](Interacao.png)

- **Luz do cursor** ilumina as células próximas ao ponteiro.
- **Ondas ao clicar** expande até três anéis simultâneos. Use o botão principal sobre a prévia normal ou a área de trabalho. O app consulta o estado do botão durante a reprodução. Cliques muito rápidos podem escapar em limites baixos de FPS. Clicar na prévia ampliada continua fechando a ampliação.
- **Paralaxe** move a cena suavemente e desloca as partículas em primeiro plano com maior amplitude.
- **Áudio do PC** liga a análise local para essa tela até ser desligada ou até encerrar a sessão do app. Em Equalizer, o áudio alimenta as barras. Nas demais cenas e nos arquivos `.glifo`, a intensidade das frequências aumenta o brilho em faixas espelhadas. A opção afeta imediatamente a prévia e o wallpaper ativo da tela, independentemente de Aplicar ou Reverter.
- **Relógio** exibe a hora local em formato de 24 horas. Selecione **CPU**, **RAM** e **GPU** separadamente e escolha um dos quatro cantos. O texto é composto por caracteres ASCII. Se a grade for pequena demais para o conjunto, reduza o tamanho do caractere ou desative alguns indicadores.
- **Reverter** recupera os efeitos e indicadores aplicados. **Desligar tudo** limpa o rascunho da interação e desliga o áudio da tela. Clique em Aplicar para guardar as mudanças. Presets visuais preservam a configuração de interação do monitor.

Os percentuais representam o sistema inteiro. CPU usa o tempo de processamento ocupado, RAM indica a carga da memória física e GPU mostra a utilização do motor gráfico mais ocupado entre os adaptadores. A consulta de GPU depende dos contadores do driver. O símbolo `--` indica que a amostra ainda está sendo preparada ou está indisponível. As leituras são compartilhadas entre os monitores e atualizadas aproximadamente uma vez por segundo enquanto há demanda.

## Coleção

Em **Biblioteca → Personalizar → Reprodução**, clique em 1, 2 ou 3 ao lado de **Meus arquivos**. Page Up e Page Down também trocam a página. As teclas 1 a 5 escolhem uma miniatura na página aberta. Navegar mantém a cena selecionada até você escolher outra. Cada monitor tem sua própria página.

| Página | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- |
| 1 | Órbita | Íris | Prisma | Fuji | Aurora |
| 2 | Singularity | Terra | Matrix | Nebula | Ocean |
| 3 | Tokyo | Sakura | DNA | Void | Equalizer |

![Dez cenas ASCII das páginas 2 e 3, em ordem de leitura](Colecao.png)

### Equalizer

Na página 3, selecione **Equalizer**. A demonstração funciona sem áudio. Clique em **Usar áudio do PC** para que as 32 bandas acompanhem a saída de reprodução padrão do Windows. Clique novamente para desligar. A escolha vale para o monitor durante a sessão. Ao reiniciar o Studio, o modo de demonstração volta a ser o padrão.

O Studio analisa o som do sistema em memória via WASAPI, sem microfone, gravação em disco ou envio pela rede. Uma única análise atende as telas habilitadas. O fluxo fecha quando nenhuma prévia ou cena ativa precisa dele. Durante o silêncio, as barras diminuem. Se a saída estiver indisponível, o aplicativo avisa e volta à demonstração. Depois de trocar de dispositivo, desligue e ligue a opção nas telas que estiverem usando o áudio.

## Personalização ao vivo

1. Em **Biblioteca**, escolha a tela e uma das 17 cenas ou abra um arquivo `.glifo`. Abra **Personalizar → Visual**.
2. Se a cena já estiver aplicada nessa tela, **Prévia ao vivo** mostra os ajustes no monitor e no painel. Se você escolheu outra cena, a prévia fica no painel até a aplicação. Trocar de monitor, voltar a Reprodução ou ocultar a janela devolve ao desktop a última aparência aplicada. Os rascunhos continuam disponíveis enquanto o app estiver aberto.
3. **Aplicar na tela** confirma e salva o rascunho do monitor selecionado. Para repetir apenas o estilo em outra cena, salve e abra um preset.
4. **Reverter** recupera o visual aplicado na tela ou os padrões quando não há cena ativa. **Padrões** restaura também o tamanho e a velocidade originais. Ambos preservam a cena, o limite de FPS e a pausa automática.

![Visual de Órbita com o preset Neon orbital](Visual.png)

### Ajustes

- Em **Paleta**, use Original, Neon, Âmbar, Jade ou Gelo. Clique na amostra para escolher RGB pelo Windows. Clique no código para digitar seis dígitos HEX. Alterar uma cor em Original inicia um gradiente de três tons a partir de cinzas. O fundo é independente.
- Arraste as barras de densidade, brilho, glow, zoom, rotação e posição. Com o ponteiro na barra, pressione ← ou → para ajuste unitário. Clique no valor à direita para restaurar apenas esse parâmetro. O glow cria um halo dentro da célula. Os caracteres continuam legíveis na vertical durante a rotação.
- Clique em **Tamanho** ou **Velocidade** para alternar as opções. Em **Caracteres**, use **Alternar conjunto** ou clique no campo e digite até 32 símbolos de ` .:-=+*~/|xoO018XAWM%#@` em ordem de intensidade. Deixe vazio para recuperar os originais. Nos campos, Enter confirma e Esc cancela.
- **Salvar preset** cria um novo JSON. Escolha um nome livre na pasta `Presets`. **Abrir preset** aceita até 16 KiB. Experimente Neon orbital, Fosforo verde e Eclipse ambar. Os arquivos usam `version` 1, `pitch` de 6, 9 ou 12 pixels, `speed` de 0.5, 1 ou 2 e um objeto `visual`. Cores aceitam `"#RRGGBB"` ou `[R,G,B]`. Os presets preservam a escolha da mídia e os limites de desempenho.
- Para voltar às miniaturas e aos controles de importação, clique em **Reprodução** ou pressione Esc fora dos campos.

A aparência é aplicada durante a reprodução. O arquivo de mídia e as camadas do projeto permanecem intactos. Se estiver atualizando uma instalação portátil, preserve a pasta `Wallpapers` com seus projetos. Encerre a versão anterior pela bandeja antes de abrir a nova.

## Uso diário

Na **Biblioteca**, selecione o monitor e clique em uma miniatura. A seta diagonal amplia a prévia. Clique na imagem ampliada ou pressione Esc para voltar. Os ajustes ficam em rascunho até a aplicação.

| Perfil | Limite | Caractere |
| --- | --- | --- |
| Eco | 12 FPS | Médio |
| Equilibrado | 24 FPS | Pequeno |
| Fluido | 60 FPS | Pequeno |

Os perfis preservam a velocidade. Para economizar mais, escolha o tamanho Grande. A pausa automática por monitor entra em ação com uma janela maximizada ou em tela cheia. A bandeja permite pausar todas as cenas e encerrar o aplicativo.

![Preferências, autoria e atalhos do Studio](Preferencias.png)

Em **Preferências**, as opções valem para o aplicativo inteiro e são salvas assim que você clica.

- **Iniciar com o Windows** registra o caminho deste executável no login do usuário atual. Se mudar a pasta, desative antes e reative depois da mudança.
- **Restaurar cenas ao abrir** recupera os monitores em que você aplicou uma cena ou iniciou uma playlist. Use Remover para tirar uma tela da restauração. Combine as duas opções para iniciar na bandeja com as cenas aplicadas.
- **FPS adaptativo** vem ligado. O limite cai para 15 FPS quando a janela em primeiro plano cobre metade do monitor, e para 12 FPS a partir de 75%. O limite escolhido nunca é ultrapassado. A verificação considera apenas uma janela e ocorre a cada 500 ms.
- **Modo jogo** pausa as cenas em todos os monitores durante o sinal de jogo Direct3D em tela cheia do Windows. Alguns jogos em janela sem bordas dependem da pausa automática por monitor.
- **Atalhos globais** permite usar Ctrl + Alt + F9 para pausar ou retomar as cenas aplicadas e Ctrl + Alt + F10 para ocultar ou abrir o painel. Se o Windows já reservou um desses atalhos, a opção fica desligada.

O player tenta recuperar superfícies perdidas quando o Explorer reinicia, mantendo as cenas aplicadas e os rascunhos separados. Os intervalos entre tentativas vão de 1 a 30 segundos. A versão Studio mantém as preferências em `studio-daily.json` na pasta de dados.

## Criar no painel

Abra **Studio** para editar o projeto de exemplo. Use **Salvar cópia** antes de trocar de projeto. **Novo** começa em branco. Para restaurar o exemplo, use **Abrir** e escolha `Constelacao.glifo-project` na pasta `Wallpapers`.

![Editor com quatro camadas do projeto Constelação](Studio.png)

1. Em **Adicionar**, importe mídia local ou abra um arquivo `.glifo`. A conversão usa o executável `glifo-create.exe` ao lado do player. Para usar um estilo próprio, escolha **Mídia + estilo** na Biblioteca, indique a receita JSON e importe o resultado no editor.
2. Crie estrelas, partículas, texto ou desenho. No texto, digite letras sem acentos e números. Em desenho, digite linhas de arte ASCII com os símbolos ` .:-=+*~/|xoO018XAWM%#@`. Use Backspace para apagar e Esc para concluir. Clique em **Digitar** para continuar.
3. Selecione uma camada. As setas junto de **Ocultar** mudam a ordem. As cores tingem o conteúdo, e branco recupera a cor original. Clique em **Efeito** para alternar entre flutuar, pulsar e nenhum.
4. Durante a reprodução, os ajustes mudam a pose inicial. Clique na linha do tempo para pausar e escolher um instante. Ajuste a posição, a escala ou a opacidade para criar uma chave. Clique na marca laranja para editar ou remover a chave. O movimento volta à pose inicial no fim do ciclo. Espaço pausa ou retoma. As setas do teclado avançam ou voltam 33 ms.
5. **Exportar para a tela** gera um novo arquivo na pasta `Wallpapers` e volta à prévia da tela escolhida. Confira e clique em **Aplicar**. Se estiver usando o player anterior, remova a cena antiga desse monitor antes de aplicar no Studio para evitar sobreposição.

O Studio usa o perfil separado `studio.txt` na pasta de dados na compilação com a opção `lab`. O projeto ativo é `Wallpapers\Studio.glifo-project`. Cada alteração é salva automaticamente. **Desfazer** (Ctrl+Z) e **Refazer** (Ctrl+Y) funcionam na sessão do editor. Uma cópia editável precisa dos arquivos .glifo referenciados na mesma pasta. Para compartilhar só a reprodução, basta enviar o arquivo exportado.

A grade tem 320 × 120 células. Um projeto aceita 12 camadas, 64 chaves por camada, duração de 100 ms a 14 s e até 128 MiB de mídias decodificadas. A exportação gera até 420 quadros. Conteúdo estático ocupa um único quadro. A primeira animação visível de mesma duração com até 420 quadros fornece os intervalos da exportação, com amostras extras nas pausas longas. Nos demais casos a amostragem é de aproximadamente 30 FPS.

## Conectar uma IA

O servidor local **glifo-mcp.exe** usa MCP por stdio e roda sob demanda. No cliente MCP, configure o caminho absoluto para o executável como comando, sem argumentos. Mantenha os três executáveis juntos. O servidor usa a mesma pasta de dados do Studio.

No Codex CLI, execute o comando abaixo dentro da pasta que contém os executáveis se quiser registrar a integração.

```powershell
codex mcp add glifo -- (Resolve-Path .\glifo-mcp.exe).Path
```

Exemplo para clientes com configuração JSON. Substitua o caminho pelo da sua instalação.

```json
{
  "mcpServers": {
    "glifo": {
      "command": "C:/Apps/GL1F0-Studio/glifo-mcp.exe"
    }
  }
}
```

Abra **Studio** para acompanhar as alterações. O painel consulta o projeto ativo a cada meio segundo enquanto está visível. O servidor também pode criar projetos com o painel fechado. Para experimentar em uma pasta independente, passe `--workspace` e o caminho da pasta ao servidor. Nesse modo a prévia por monitor fica desativada.

Experimente pedir à IA

> Leia o projeto, salve uma cópia e mantenha o texto como está. Troque a cor das partículas para azul e adicione um efeito de pulsação. Mostre uma prévia no segundo 2 e outra no segundo 4. Aguarde antes de exportar.

| Ferramenta | Uso |
| --- | --- |
| get_project | Ler o projeto e listar arquivos de mídia e projetos locais |
| create_project, open_project, save_project | Criar, abrir e salvar cópias com extensão .glifo-project |
| import_media | Converter imagem, GIF ou vídeo da pasta Wallpapers e adicionar ao projeto |
| add_layer, update_layer, move_layer, remove_layer | Editar camadas por índice, a partir de zero e do fundo para o topo |
| add_effect, set_palette, add_keyframe | Definir efeito, cor multiplicadora RGB inteira e pose no instante em ms |
| get_preview | Obter PNG de 1280 × 720 no instante escolhido |
| get_performance | Medir o tempo médio de composição de 60 grades no processo MCP. A medição exclui rasterização, GPU e reprodução na área de trabalho |
| export_wallpaper | Gerar arquivo .glifo com nome novo |
| apply_wallpaper | Solicitar a prévia no painel aberto para um monitor. O retorno confirma apenas o envio do pedido. Clique em Aplicar no painel para efetivar |

O servidor não solicita chave de API nem abre porta de rede. Ele aceita nomes de arquivo locais em Wallpapers. O cliente de IA pode enviar ao provedor os dados que receber das ferramentas, inclusive nomes de arquivos, projetos e prévias. Use uma pasta dedicada com o conteúdo que desejar disponibilizar.

## Compilar e testar no Windows

```powershell
cargo build --workspace --release --all-features --locked
cargo test --workspace --release --all-features --locked
python tests/mcp.py
```

Os executáveis saem em `target\release`. O player compilado se chama `glifo.exe`. O pacote de demonstração usa o nome `GL1F0-Studio.exe`.
