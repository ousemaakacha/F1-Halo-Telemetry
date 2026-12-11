# Storage Management — RIE v7.3

## Scopo e limiti

La pagina nativa **Storage Management** inventaria l'archivio configurato nel
recorder. Non esiste retention automatica: nessun file viene cancellato per
raggiungere un budget. Il recorder arresta l'ammissione e conserva i dati quando
una risorsa non permette di proseguire in sicurezza.

Scansione, lettura dei metadati, verifica delle catture e cancellazione avvengono
su worker separati. Il thread UI mostra snapshot del catalogo; UDP e RIE non
scansionano directory e non eseguono hashing o operazioni disco del recorder.
Le API di scrittura offline precedenti rimangono utilizzabili: il controllo
globale descritto qui è collegato al servizio recorder controllato dell'app.

## Configurazione

| Impostazione | Default v7.3 | Significato |
| --- | ---: | --- |
| `storage.budget_bytes` | 21.474.836.480 B, 20 GiB | Limite dell'intero archivio; `null` lo disattiva esplicitamente |
| `storage.reserve_bytes` | 2.147.483.648 B, 2 GiB | Riserva prudente sul volume di destinazione |
| Segmento recorder | 256 MiB | Rimane la preferenza preesistente, se modificata |
| Budget singola cattura | 4.096 MiB | Rimane la preferenza preesistente, se modificata |
| Margine di finalizzazione | 64 MiB | Margine del budget globale durante l'ammissione, separato dalla riserva disco |

I vecchi settings senza `storage` ricevono i default in memoria. Le preferenze
originali non vengono riscritte dalla migrazione di lettura. **Apply and save**
salva la configurazione mediante il percorso esistente. Nel pannello budget e
riserva sono espressi in MiB; il riepilogo usa GiB binari.

La precedente soglia `recording.min_free_bytes` resta conservata. All'avvio il
writer usa il massimo fra quella soglia e la riserva storage. Aumentare la riserva
durante la cattura aumenta il controllo effettivo; diminuirla non riduce la
soglia già congelata nelle opzioni della cattura corrente.

Il budget globale accetta 64 KiB–1 TiB; una configurazione troppo piccola per
il margine blocca l'avvio. La riserva accetta 0–1 TiB. Disattivare il budget
globale non disattiva il budget per cattura o i controlli dello spazio libero.

Al 90% compare un avviso. Se l'archivio è già oltre il limite, i dati restano
intatti e nuove registrazioni vengono rifiutate. L'utente può modificare il
limite oppure eseguire una pulizia manuale autorizzata.

## Misure e catalogo

Il riepilogo mostra percorso, used/budget, spazio libero del volume, numero di
catture, byte protetti, non protetti, incompleti, non classificati e candidati
alla pulizia. Espone anche il budget della singola cattura e l'istante UTC
dell'ultima scansione riuscita. Un valore assente resta **Unavailable/Pending**.

`used_bytes` somma le lunghezze logiche una sola volta per identità stabile
volume/file. Hard link e dipendenze condivise non vengono contati due volte.
Non è una misura dei cluster allocati, né dello spazio fisico garantito dopo
una cancellazione. Sparse file, compressione del filesystem e altri processi
possono rendere diversi i due valori. `free_bytes` è la misura effettiva esposta
da Windows per il volume, disponibile all'utente corrente.

Protetti, non protetti e non classificati sono categorie disgiunte. I byte di
registro storage sono separati in `metadata_bytes`. Gli incompleti sono un
sottoinsieme che può appartenere alle prime due categorie, non una quarta
quantità da sommare. File protetti per percorso ma privi di manifest valido
rimangono protetti e non eliminabili.

La scansione raccoglie file annidati per il totale, senza attraversare reparse
point. Le catture gestibili sono gruppi con manifest nella radice dell'archivio;
gli altri file restano non classificati e non eliminabili. I limiti sono 20.000
file/elementi in attesa, 512 directory visitate, profondità 16, JSON di metadati
8 MiB e manifest 4 MiB. Un errore o un limite non produce un inventario
parziale presentato come completo.

I JSON vengono letti mediante `BufReader` entro i limiti indicati. La verifica
prestazionale ha individuato e corretto letture per byte non bufferizzate che
prolungavano l'inventario oltre la soglia del ledger. La correzione non cambia
formato, parser JSON, criteri di verifica o risultati analitici.

Il Session Manager legge Capture ID, data UTC, circuito osservato, tipo sessione
numerico, sorgenti, versione algoritmo, durata fra apertura e finalizzazione,
frame, giri, byte, segmenti, completezza e protezione dai metadati effettivi.
La durata include pause e attesa: non è tempo di guida. Un circuito sconosciuto
non viene dedotto dal nome del file o dalla lunghezza pista. Il tipo sessione
resta il codice osservato; informazioni mancanti non vengono inventate.

Ordinamenti: **Newest**, **Largest**, **State**. La lista supporta selezione
multipla; i dettagli descrivono la prima cattura selezionata. **Open folder**
apre l'archivio; **Open report** apre il `.run.json` esistente. I dettagli sono
scorribili. I valori del recorder attivo provengono dal servizio autorevole.

`verified` nell'inventario indica concordanza del manifest con run e diagnostica
salvati, compreso Capture ID e statistiche, con integrità precedentemente
registrata. La scansione non rilegge tutti i segmenti per riverificarli.
Prima di cancellare, invece, il servizio esegue un Replay integrale sotto lock.

## Controlli delle risorse

Prima dell'avvio il worker verifica inventario corrente, spazio libero,
riserva e margine. Il writer riceve un ledger specifico della cattura; a ogni
record verifica atomicamente budget globale e margine prima di scrivere.
La scansione di background aggiorna i byte esterni alla cattura ogni 5 secondi.
Un inventario non disponibile, oppure vecchio di oltre 15 secondi, blocca la
scrittura quando il budget globale è abilitato.

Si tratta di una politica applicativa campionata, non di una quota imposta dal
filesystem. Un altro processo può aggiungere file fra due scansioni o consumare
spazio dopo un controllo. Il writer mantiene i controlli effettivi dello spazio
libero prima della rotazione e durante l'append secondo l'intervallo esistente.
I/O, sync e finalizzazione possono comunque fallire: questi errori restano
visibili, i dati recuperabili vengono conservati e `complete=true` non viene
pubblicato come esito di una cattura interrotta per risorse.

In fase di chiusura il margine è utilizzabile per footer, manifest e sidecar.
Prima di salvare run e diagnostica vengono calcolati i byte serializzati,
controllati il ledger e lo spazio necessario. Non viene saturato il disco per
provare questa logica: i test impiegano valori controllati e directory temporanee.

Le classi d'errore distinguono budget singola cattura, budget globale, spazio
libero, I/O/finalizzazione e verifica. Lo stato conserva anche la fase in cui
è emerso il primo errore; un errore secondario di verifica non nasconde quello
originario. Automatic non riprova ripetutamente sulla stessa chiave dopo un
fallimento delle risorse; una modifica delle opzioni storage può sbloccare
quel fallimento. Non rimuove un blocco dovuto a Stop esplicito.

## Protezione persistente

`validation/protected-datasets-v7.3.json` contiene gli ID e i percorsi congelati
dei dataset ufficiali ricostruiti dalle evidenze del progetto. La policy viene
inclusa nel binario e nella sua identità di build. Gli ID sono protetti anche
se i file vengono rinominati. I percorsi tutelano artefatti storici privi di un
manifest classificabile. La protezione coinvolge manifest, segmenti, run,
diagnostica e report collegati per Capture ID.

**Protect** aggiunge altri ID a `.f1rie-protection.json` nell'archivio. Il
registro viene scritto con file temporaneo esclusivo, sync e sostituzione.
La GUI non offre rimozione della protezione; nessuna azione può rimuovere
accidentalmente la protezione compilata dei dataset di regressione.

Capture ID duplicati, manifest danneggiati, dipendenze mancanti, JSON non
attribuiti con certezza, file condivisi e percorsi protetti impediscono cleanup.
Un file non classificato non diventa eliminabile perché ha nome simile a
un'altra cattura o hash uguale. Copie byte-identiche possono avere dipendenze
diverse e non vengono cancellate automaticamente.

## Pulizia manuale

1. Selezionare esplicitamente catture non protette. Attendere la chiusura di
   qualsiasi registrazione, verifica o export in corso.
2. Premere **Delete selected** per richiedere un'anteprima al worker.
3. Rivedere numero catture, Capture ID, elenco completo file e byte logici.
   L'anteprima accetta al massimo 32 catture, 128 file e 16.000 byte di nomi.
4. Usare **Review & delete**, quindi confermare la finestra nativa, predefinita
   su **No**. La cancellazione è **irreversibile**, senza Cestino.

Una selezione non eliminabile viene rifiutata prima della conferma. La conferma
non rende valida una selezione cambiata: il worker ricrea l'inventario e confronta
ogni identità, dimensione, modifica e protezione con l'anteprima precedente.

Il servizio serializza cleanup, protezione, export e lifecycle attraverso una
lease di mutazione e il worker storage. Cleanup è bloccato per l'intera cattura,
drain, finalizzazione e verifica, non soltanto durante REC. Blocca il registro
di protezione e apre tutti i file selezionati negando scrittura e cancellazione
concorrenti. Tiene aperte le directory di ogni componente del percorso per
impedirne lo scambio durante l'operazione.

Sono ammessi solo percorsi locali di disco, canonici e contenuti nell'archivio.
Traversal, componenti ambigui, UNC/device path, symlink, junction e altri reparse
point sono rifiutati. I file devono essere regolari, con identità stabile e un
solo hard link. La rimozione avviene tramite gli handle già verificati con
`SetFileInformationByHandle(FileDispositionInfo)`, non riaprendo nomi risolti
in precedenza. Il Replay sotto questi lock deve confermare la recuperabilità
fisica dichiarata prima della prima rimozione.

Gli errori parziali sono riportati insieme ai nomi rimasti. Il risultato
riporta byte logici dei file rimossi e spazio libero del volume prima/dopo,
senza dichiarare che la loro differenza sia spazio fisico liberato dalla sola
operazione. Altri processi possono modificare lo spazio del volume. Non esiste
rollback automatico di una cancellazione parziale.

## Compatibilità della sostituzione manifest

Gli snapshot dell'inventario aprono solo gli attributi, condividendo lettura,
scrittura e cancellazione. Un test riproducibile ha mostrato che la precedente
sostituzione manifest poteva ancora fallire con un lettore aperto. Il recorder
usa ora la rinomina atomica documentata `FileRenameInfoEx`, con replace/POSIX:
il lettore conserva il vecchio oggetto e nuovi open vedono il manifest nuovo.
Il file è sincronizzato prima e dopo. Sui filesystem che non supportano
l'operazione viene mantenuto il fallback precedente; un errore resta errore,
senza dichiarazione falsa di integrità. È testato sul volume Windows locale;
altri filesystem e fault di alimentazione non sono certificati.

Contratto API: [Microsoft FILE_RENAME_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info)
e [FileRenameInformationEx](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/4217551b-d2c0-42cb-9dc1-69a716cf6d0c).

## Inventario offline

```powershell
& .cache/rie-v7-3-20261210-6a1e/target/release/race-intelligence.exe `
    storage-inventory exports inventario-nuovo.json
```

Il comando legge l'archivio e crea esclusivamente il JSON di destinazione, che
deve essere nuovo. Non effettua cleanup e non crea un registro di protezione.
L'audit della consegna e le prove di preservazione sono collegati dal
[report v7.3](RIE_V7_3_RECORDER_STORAGE_REPORT.md).
