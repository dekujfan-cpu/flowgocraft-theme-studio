# FlowgoCraft Theme Studio

Editor grafico per creare temi di colore **FlowgoCraft / Flowgorithm** (file `.fclr`).

Scegli i colori di pagina, blocchi e testi, guarda l’anteprima del diagramma di flusso e salva il tema. Puoi partire dai preset Classico e Scuro, oppure aprire un `.fclr` già esistente. Si possono anche impostare uno sfondo fotografico e le sfumature dei blocchi.

## Download

I file pronti da usare stanno nella [pagina Releases](../../releases) di questo repository (vengono creati in automatico quando pubblichi un tag `v*`, per esempio `v0.1.0`).

| Sistema | File | Come avviarlo |
| --- | --- | --- |
| Linux (Debian, Ubuntu, Linux Mint, x86_64) | `flowgocraft-theme-studio_0.1.0_amd64.deb` | doppio clic, oppure il comando qui sotto |
| Windows 10/11 (64 bit) | `flowgocraft-theme-studio.exe` | doppio clic |
| macOS 11 o successivo (Apple Silicon e Intel) | `flowgocraft-theme-studio_0.1.0_universal.dmg` | apri l’immagine e trascina l’app in Applicazioni |

### Linux

```bash
sudo apt install ./flowgocraft-theme-studio_0.1.0_amd64.deb
flowgocraft-theme-studio
```

Il pacchetto aggiunge anche la voce di menu **FlowgoCraft Theme Studio**. Le finestre di apertura e salvataggio usano il portale del desktop (`xdg-desktop-portal`), già presente su Ubuntu, Fedora e distribuzioni simili.

### Windows

Non serve un installer. Scarica `flowgocraft-theme-studio.exe` e avvialo. SmartScreen può chiedere conferma perché il file non è firmato: scegli **Ulteriori informazioni** e poi **Esegui comunque**.

### macOS

Apri il `.dmg` e copia **FlowgoCraft Theme Studio** in Applicazioni. Al primo avvio macOS può bloccare l’app perché non è firmata né notarizzata. In quel caso: Impostazioni di Sistema → Privacy e sicurezza → **Apri comunque**. In alternativa, dal Terminale:

```bash
xattr -dr com.apple.quarantine "/Applications/FlowgoCraft Theme Studio.app"
```

## Cosa fa il programma

- Preset **Classico** e **Scuro**
- Colori di pagina, finestra, linee e di ogni tipo di blocco (inizio, fine, dichiarazione, assegnazione, input, output, decisione, ciclo, chiamata, commento)
- Sfumature e opacità dei blocchi
- Immagine di sfondo (PNG, JPEG, WebP)
- Importazione ed esportazione `.fclr`

## Compilare dal codice

Serve [Rust](https://rustup.rs/) stabile.

```bash
cargo run --release
```

Pacchetti, da eseguire sul sistema giusto:

```bash
./packaging/linux/build-deb.sh    # Linux, produce dist/*.deb
cargo build --release             # Windows, produce target/release/*.exe
./packaging/macos/build-dmg.sh    # macOS, produce dist/*.dmg
```

Il `.dmg` si può creare solo su un Mac: l’immagine disco contiene un’app macOS e `hdiutil` non esiste su Linux o Windows. Su GitHub il workflow [Release packages](.github/workflows/release.yml) compila i tre file sui runner Linux, Windows e macOS.

Per pubblicare una release:

```bash
git tag v0.1.0
git push origin v0.1.0
```

Dopo qualche minuto i tre file compaiono nella release associata al tag.

## Licenza

Questo progetto è distribuito sotto licenza [MIT](LICENSE): puoi usare, copiare, modificare e distribuire il codice liberamente, anche a fini commerciali, purché mantenga l’avviso di copyright e il testo della licenza.
