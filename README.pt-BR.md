![GL1F0](docs/banner.png)

# GL1F0 Studio

**Wallpapers animados em ASCII para Windows x64.** Escolha entre 17 cenas geradas em Rust, converta suas mídias ou monte uma composição no Studio. A reprodução funciona offline.

[Baixar para Windows](https://github.com/lucaseodr/GL1F0/releases/latest) · [English](README.md) · [Guia](docs/studio.md) · [Novidades](CHANGELOG.md)

![Biblioteca e prévia por monitor](docs/Biblioteca.png)

[Code signing policy](SECURITY.md#code-signing-policy) · [Privacidade](SECURITY.md#privacy-policy)

## Primeiros passos

O app segue o idioma do Windows e usa inglês quando o idioma não é compatível. Em **Preferências → Idioma**, escolha Automático, PT-BR, EN ou ES. A mudança é imediata. O idioma do instalador é independente.

Six Seven e Ronin são cenas ASCII originais de Lucas Reis, incorporadas ao executável. A invocação usa nove quadros. No Ronin, só as folhas se movem.

1. Baixe o instalador `setup-x64.exe`. Escolha onde instalar o programa e onde guardar seus dados. Para usar sem instalar, extraia o ZIP portátil inteiro em uma pasta gravável e abra `GL1F0-Studio.exe`.
2. Na **Biblioteca**, selecione o monitor, escolha uma cena e clique em **Aplicar na tela**. Use **Panorama** para unir as telas ou **Playlists** para alternar as cenas por horário.
3. Em **Personalizar**, ajuste caracteres, cores, velocidade, FPS e interação por monitor. O áudio é opcional.
4. Importe uma imagem, GIF ou vídeo e experimente combinar camadas no **Studio**. Para conectar uma IA, configure o [servidor MCP](docs/studio.md) local.

Feche o GL1F0 pela bandeja e encerre o cliente MCP antes de atualizar. Mantenha a pasta de dados anterior para continuar usando seus projetos. Selecionar uma nova pasta mantém os arquivos na antiga. A desinstalação preserva seus dados.

## Compilar

Use Rust estável para `x86_64-pc-windows-msvc`, ferramentas de C++ do Visual Studio e Windows SDK.

```powershell
cargo build --release --locked --workspace --all-features
.\target\release\glifo.exe
```

[Contribuição](CONTRIBUTING.md) · [Segurança](SECURITY.md) · [Conversor](docs/criador.md)

Autor original Lucas Reis - lucaseodr · [GPL-3.0-only](LICENSE) · [Créditos](COPYRIGHT)
