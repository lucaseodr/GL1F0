# GL1F0 Lab · criação de wallpapers

O Lab é uma edição experimental do player. Mantém os perfis em `%LOCALAPPDATA%\Glifo\lab.txt`, separados da versão anterior. A primeira abertura mostra a prévia de **Gato orbital** quando esse arquivo está na pasta Wallpapers. Para evitar sobreposição, remova o wallpaper anterior da tela desejada antes de aplicar uma cena do Lab. A prévia pode ser usada com a outra versão aberta.

## Usar o painel

1. Abra **GL1F0-Lab.exe** e escolha a tela no topo.
2. Clique em **Abrir .glifo** para escolher uma criação salva, **+ Criar de mídia** para converter um arquivo ou **Mídia + estilo** para escolher a mídia e depois uma receita JSON. O arquivo `orbita.json` é um exemplo para figuras escuras em fundo claro.
3. Confira a prévia. **Espaço** pausa ou retoma a cena. O limite de 60 FPS permite exibir intervalos de 30 e 40 ms sem forçar a repetição de quadros inalterados. Ajuste o tamanho do caractere e a velocidade como preferir.
4. **Enter** aplica só na tela selecionada. Para encerrar a reprodução, clique em **Remover**. Fechar uma janela com cenas aplicadas mantém o player na bandeja.

O criador grava cópias na pasta **Wallpapers** ao lado do executável. Use uma pasta gravável. Para compartilhar, envie apenas o arquivo `.glifo`. Imagens fixas geram um quadro. GIF, APNG, WebP animado e vídeos curtos geram loops sem áudio. PNG, JPEG e WebP estáticos também funcionam. MP4, MOV, M4V, AVI, WMV e WebM dependem dos codecs disponíveis no Windows. O limite é 600 quadros ou 64 MiB de células por arquivo, o que vier primeiro. Para um vídeo maior, use um trecho curto. A arte é amostrada em até 320 × 120 caracteres. O player preserva a proporção da grade em outros monitores.

## Criar com qualquer chat

Abra `prompt.txt`, copie as instruções no chat escolhido e descreva a estética. Para preservar a privacidade, descreva a mídia sem anexá-la. Salve a resposta JSON em UTF-8 e use **Mídia + estilo** no painel. O modelo controla a paleta, a rampa de caracteres, a curva de brilho, o contraste, a velocidade, a inversão e o recorte de figuras escuras. A conversão local preserva a sequência da mídia. O player não executa código do modelo.

Para criar sem nenhum arquivo de origem, peça ao chat uma sequência em `art` de até 96 × 54 caracteres por quadro, com linhas do mesmo comprimento. Use o comando abaixo na pasta do Lab e abra o resultado pelo painel.

```powershell
.\glifo-create.exe - .\Wallpapers\desenho.glifo .\desenho.json
```

## Conexão direta opcional

O cliente aceita um endpoint HTTP de Chat Completions com resposta em `choices[0].message.content`. Use HTTPS fora do computador. O endereço abaixo é apenas um exemplo de servidor local já instalado. Substitua o modelo por um identificador disponível no seu servidor. Se precisar de autenticação, configure `GLIFO_AI_KEY` no ambiente do processo. Nunca coloque o segredo no JSON, na URL ou no prompt.

```powershell
$env:GLIFO_AI_URL = "http://127.0.0.1:1234/v1/chat/completions"
$env:GLIFO_AI_MODEL = "meu-modelo"
.\glifo-create.exe .\gato.gif .\Wallpapers\neon.glifo --ai "Azul elétrico e estrelas para um gato preto"
.\glifo-create.exe - .\Wallpapers\estrela.glifo --ai "Estrela pulsando em três quadros"
```

`--ai` envia apenas instruções e texto. Para um modelo com visão, `--vision` envia também uma composição PNG de até três miniaturas para o endereço configurado. O envio precisa ser solicitado a cada uso e pode gerar cobrança pelo provedor. A receita recebida fica em um JSON ao lado da criação. Se o provedor usa outro protocolo, use o fluxo manual com `prompt.txt` ou um adaptador compatível. Nenhuma configuração de IA é necessária para abrir ou importar mídia pelo painel.

## Converter e exportar localmente

```powershell
.\glifo-create.exe .\gato.gif .\Wallpapers\gato.glifo .\orbita.json
.\glifo-create.exe --preview .\Wallpapers\gato.glifo .\amostra.png
.\glifo-create.exe --preview .\Wallpapers\gato.glifo .\amostra.gif
```

Escolha destinos novos. A prévia PNG usa o primeiro quadro e o GIF reduz as cores para uma paleta fixa. A reprodução no player usa RGB de 24 bits.

## Compilar no Windows

```powershell
.\dev.ps1 build --release --locked --features lab
.\dev.ps1 build --release --locked -p glifo-create
.\dev.ps1 test --workspace --all-features --locked
python creator/tests/bridge.py
```

O último teste usa um servidor simulado local e verifica os dois tipos de envio e a criação sem mídia. Para montar o Lab, coloque `glifo.exe` e `glifo-create.exe` na mesma pasta, com `creator/prompt.txt`, `creator/styles/orbita.json` e uma subpasta `Wallpapers`. As mídias pessoais e os resultados não são versionados.
