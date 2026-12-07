# Gateway UDP locale

Il gateway è l'unico ricevitore della telemetria del gioco. Inoltra una copia
identica di ogni datagramma a ogni destinazione configurata. Halo e gli altri
programmi continuano a ricevere normali pacchetti EA/Swofty su porte distinte;
non servono un nuovo protocollo client, un account o una modifica agli overlay.

## Configurazione pronta

Il file `gateway.json` contiene:

```json
{
  "listen": "127.0.0.1:20777",
  "destinations": [
    "127.0.0.1:20778",
    "127.0.0.1:20779"
  ]
}
```

| Componente | Configurazione |
|---|---|
| F1 25 / Season Pack | UDP On, IP `127.0.0.1`, porta `20777`, Broadcast Off |
| Gateway | Ingresso `20777`, copie su `20778` e `20779` |
| F1 Halo Telemetry | Connection, UDP port `20778`, Apply and save; Demo disattivata |
| Altra integrazione | Porta di ricezione `20779` |

Impostare nel gioco 60 Hz e il formato accettato da tutti i programmi: 2025 per
F1 25 base, 2026 per le funzioni del Season Pack. Il gateway non converte un
formato nell'altro e conserva anche i pacchetti Swofty e gli ID sconosciuti.

Prima dell'avvio, spostare Halo e ogni altro ricevitore dalla porta `20777`.
Il gateway rifiuta una porta già occupata; non chiude gli altri programmi e
non cambia automaticamente le loro impostazioni o quelle del gioco.

Avviare **Avvia-gateway.cmd**, poi le applicazioni e la sessione del gioco.
Lasciare aperta la console del gateway. Il gioco può continuare a essere avviato
da Swofty: l'addon e il feed Shared Memory restano indipendenti dall'inoltro.
Halo riceve UDP e può combinarlo con il feed Swofty secondo i controlli esistenti.

Per un software che richiede obbligatoriamente la `20777`, modificare l'ingresso
del gateway e la porta nel gioco, per esempio `20770`, e usare `20777` come una
delle destinazioni. L'ingresso deve avere una porta diversa da tutte le uscite.

## Aggiungere integrazioni

Aggiungere a `destinations` l'indirizzo di ogni programma, ad esempio
`127.0.0.1:20780`, e impostare quella porta nel programma corrispondente.
Salvare il file e riavviare il gateway. La prima versione usa configurazione
statica e trasporto locale loopback; non introduce discovery, API web o LAN.

Le uscite funzionano indipendentemente: un programma può essere chiuso o aperto
in seguito mentre gli altri continuano a ricevere. I socket di invio sono separati
e non bloccanti, per isolare errori e impedire attese su una singola uscita.
I contatori distinguono pacchetti ricevuti, invii accettati dal sistema ed errori
per destinazione. UDP non conferma che un'app sia aperta o abbia elaborato i dati;
un contatore di invio non viene presentato come prova di connessione o consegna.

Ogni datagramma mantiene dimensioni e byte originali, inclusi UID, indici,
contatori frame e tempi. Il gateway non memorizza, normalizza, deduplica,
ricostruisce o inventa valori. I timestamp locali di ricezione appartengono
ai singoli consumer; l'IP/porta sorgente di rete è quello del gateway.

Se il gateway si chiude, le copie UDP si interrompono. Halo mantiene le normali
politiche di scadenza/fallback Swofty; gli altri software applicano le proprie.
Se UDP è disattivato nel gioco, il gateway non dispone di dati da distribuire.

## Compilazione e diagnostica

`scripts/Build.ps1` compila anche `target/release/f1-telemetry-gateway.exe`.
Per avviarlo direttamente dalla radice del progetto:

```powershell
.\target\release\f1-telemetry-gateway.exe --config .\gateway.json
```

`Ctrl+C` termina il processo e rilascia i socket. `--help` elenca gli argomenti;
`--quit-after 10` limita una prova a dieci secondi. Il gateway legge soltanto
la configurazione all'avvio e stampa riepiloghi periodici; non crea catture su disco.
Il pacchetto generato da `scripts/Package.ps1` include EXE, configurazione e launcher.

| Sintomo | Controllo |
|---|---|
| Errore all'apertura della porta | Un altro programma ascolta ancora sull'ingresso; cambiarne la porta o scegliere un altro ingresso |
| Ricevuti zero pacchetti | UDP del gioco On; IP/porta del gioco devono corrispondere a `listen` |
| Una sola app senza dati | Porta dell'app uguale alla sua destinazione; formato EA compatibile |
| Configurazione rifiutata | Indirizzi loopback numerici, stessa famiglia IP, porte non nulle nelle uscite, niente duplicati o reinvio all'ingresso |
| Errori su una destinazione | Consultare il codice OS stampato; gli altri invii proseguono |
| Dati arrivano ma il programma non li riconosce | Il relay conserva il formato originale, incluse estensioni Swofty; il consumer deve supportarlo |

## Verifica

I test usano porte effimere loopback e non occupano `20777`. Coprono copie
identiche verso due consumer, datagrammi vuoti e grandi, ID sconosciuti,
consumer assente/riaperto, errore su una sola uscita, porta occupata, rilascio
dei socket e avvio del binario con configurazione esterna.

```powershell
cargo +stable-x86_64-pc-windows-gnu test --locked --test gateway -- --test-threads=1
cargo +stable-x86_64-pc-windows-gnu bench --locked --bench gateway
```

Il benchmark usa traffico sintetico locale, due consumer e verifica dei byte.
Misura il percorso invio/ricezione completo locale, non gli FPS del gioco o
la latenza ottica. Risultati effettivi e limiti sono in [PROJECT_STATUS.md](PROJECT_STATUS.md).
