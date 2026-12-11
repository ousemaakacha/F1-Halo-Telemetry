# Registro BUG/IMP — RIE v7.3

Aggiornamento dell'11 dicembre 2026. Le voci precedenti rimangono nei registri
storici dei report [v7](RIE_V7_STABILIZATION_REPORT.md),
[v7.1](RIE_V7_1_HOTFIX_REPORT.md) e
[v7.2](RIE_V7_2_SDK_COMPATIBILITY_REPORT.md). Nessuna loro evidenza reale viene
riscritta come validazione della v7.3. Risultati misurati, artefatti e gate
complessivo sono nel [report v7.3](RIE_V7_3_RECORDER_STORAGE_REPORT.md).

| ID | Implementazione | Verifica automatica locale — PASS | Stato reale nuova Release |
| --- | --- | --- | --- |
| BUG-014 | Stop disponibile durante cattura attiva in tutte le modalità; hotkey coerente; blocco Automatic sulla SessionKey dopo Stop esplicito | Test servizio, coda, lifecycle, controlli Win32, replay e shutdown | NOT_TESTED; Test A–C |
| IMP-014 | Inventario asincrono, Storage Overview, Session Manager, budget globale distinto dal budget cattura, riserva, cleanup manuale con anteprima | Test su directory sintetiche, inventario reale read-only e benchmark storage | NOT_TESTED; Test D |
| IMP-015 | Protezioni compilate di Capture ID e percorsi storici; registro persistente per ulteriori ID; nessuna rimozione in GUI | Concordanza gruppi/dependency, protezione, hard link/reparse, rivalidazione cleanup e hash di preservazione | Inventario dei dati precedenti leggibile; cleanup reale non eseguito |
| IMP-018 | Journal bounded di 128 eventi comando con ID, origine, consegna/rifiuto, epoca, cattura e latenza | Coda piena/disconnessa, comandi duplicati, target obsoleto e correlazione Stop fino a completamento | NOT_TESTED nell'uso reale della nuova UI |
| IMP-019 | Fasi autorevoli Idle/Starting/Recording/StopRequested/Draining/Finalizing/Verifying/Saved/Error; blocco Start/Reset/Export prematuri | State machine, controlli effettivi Win32, errore primario conservato e associazione export | NOT_TESTED; Test A–D |

Tutti i cinque interventi sono **IMPLEMENTED / VERIFIED_LOCAL (PASS)**. La nuova
validazione reale rimane **NOT_TESTED**; il limite host relativo alla creazione
di symlink è documentato nel report e nel gate.

## BUG-014: evidenza e limiti della diagnosi

Il report originale è conservato in
`.cache/bug-014-diagnostic-20261210-3dbf8c69/BUG-014-report.md`.
Il codice v7.2 mostrava Stop & Save quando `recording=true`, ma abilitava il
pulsante soltanto in Manual; il worker filtrava Stop per Manual e la hotkey
seguiva lo stesso vincolo. La cattura Test 4 risultava **Automatic**. La chiusura
ordinata ha salvato una cattura fisicamente completa e verificata.

Il singolo clic originario non è stato osservato. Non è stato dimostrato un
deadlock, un comando subordinato ai datagrammi UDP o una corruzione causata da
Reset acquisition. La correzione riguarda il contratto dei comandi e il lifecycle;
non modifica l'ammissione dei giri, la fusione o la politica dei riferimenti.

## Problemi individuati durante la verifica v7.3

Il nuovo inventario ha permesso di riprodurre un conflitto fra un handle lettore
del manifest e la precedente sostituzione atomica. Il test manteneva aperto
l'handle usato in produzione e otteneva Access denied e conteggi manifest non
finalizzati. La sostituzione recorder con `FileRenameInfoEx` e condivisione degli
attributi ha risolto lo stesso test; il fault I/O intenzionale continua a
rimanere un errore, senza falsa completezza. Log originali conservati nel
percorso artefatti v7.3. Questo è un difetto scoperto nello sviluppo del nuovo
storage, non la root cause retroattiva del Test 4.

I test nativi hanno individuato sovrapposizioni della nuova pagina a finestre
basse: la geometria è stata corretta mantenendo i controlli reali nei controlli
di layout e DPI. Il vecchio test UDP usava una cattura direttamente in `%TEMP%`:
il nuovo preflight tentava correttamente l'inventario della directory padre e
raggiungeva il limite di scansione. Il test ora usa una propria directory
sacrificabile; limiti di sicurezza e asserzioni su UDP, raw, losses e replay
rimangono invariati.

## Lavoro ancora escluso

Retention automatica, compressione, Driving Coach, Adaptive Learning, Virtual
Race Engineer, Battle Assistant e nuove funzioni AI non sono implementati.
Gate Fase 2 **CHIUSO**. Le prove reali residue sono nel
[protocollo v7.3](RIE_V7_3_REAL_WORLD_TEST_PLAN.md).
