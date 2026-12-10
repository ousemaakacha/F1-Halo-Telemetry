# RIE v7 — piano di validazione reale

Data: 10 dicembre 2026. **NOT_TESTED sulla nuova Release; gate Fase 1 CLOSED.**
Il replay di catture v6 e i simulatori nativi non sostituiscono le seguenti prove.
Non avviare Driving Coach o Adaptive Learning durante questa raccolta.

## Preparazione e artefatti

1. Uscire normalmente dall'app precedente. Non avviare due receiver sulla stessa
   porta. Usare `Avvia-RIE-v7.cmd`; verificare percorso e SHA nel report v7.
2. Le preferenze reali osservate sono app `127.0.0.1:20778`, Manual; gateway
   `127.0.0.1:20777` verso `20778/20779`. Controllare anche la porta nella schermata
   del gioco: non è stata osservata direttamente da Codex e non va presunta.
3. Tenere raw UDP e frame normalizzati abilitati per A/B e le verifiche di parser.
   Annotare impostazioni, versione gioco/mod/SDK, circuito, modalità, assistenze,
   setup, compound, meteo e qualunque modifica intenzionale. Non cambiare porte.
4. Per ogni prova salvare manifest, tutti i segmenti, `.run.json`, `.diagnostics.json`,
   report esportato, note e video con timestamp. Attendere la verifica di Stop & Save.
   `capture_content=AnalyticalFrames`, frame > 0, perdite/errori e completezza vanno
   controllati separatamente. Una cattura Empty non è una prova riuscita.
5. Replay normalizzato della stessa cattura con il CLI v7: confrontare **l'intero
   oggetto analysis**, senza eliminare campi. Riparsing UDP è una verifica separata;
   non ricostruisce peer, polling OS o Live assente dai file.

## A — UDP-only, primo TT e metadati

- Avvio TT con tratto negativo di preparazione, primo giro completo e almeno altri
  due puliti. Il primo giro lanciato deve iniziare alla partenza osservata; una
  registrazione iniziata a metà giro deve conservare `partial_start`.
- Due pause nello stesso giro: circa 10–15 s e oltre 60 s. Fare anche una pausa
  vicino alla linea. Il solo tempo reale non deve contaminare il tempo di guida.
- Due Flashback nello stesso giro e uno attraverso il traguardo. Annotare target
  visibile e tempi: rollback supportato solo con copertura, giri Flashback esclusi
  dai riferimenti, giro pulito successivo ammissibile se ha tutti i prerequisiti.
- Prima mantenere invariati setup/assistenze. In una prova separata cambiare TC o
  differenziale: il report deve mostrare campo, valori e stamp; il rifiuto resta.

Accettazione: nessun gap/reversal originato dalla sola preparazione; pause con
continuità verificate se supportate; nessuna promozione dopo perdita reale;
storia ufficiale e reference coerenti dopo conferme/invalidazioni tardive.

## B — Mixed effettivo

- Stesso circuito, modalità e condizioni di A; entrambe le sorgenti realmente attive.
- Verificare `MixedCompatible`, successi di fusione e `last_fusion_evidence`:
  giocatore Live documentato, nome EA unico **fra attivi**, sessione/progressione
  freschi. UID e indici diversi sono normali. Annotare nome e `active_cars`.
- Ripetere primo giro, pausa lunga e Flashback. Provare scomparsa e ritorno Live
  mantenendo EA: il dominio analitico, riferimenti e input EA devono restare coerenti.
- Leggere contributi **per campo**, source/frame/age e associazioni; non usare il
  solo HUD Mixed come prova che Live abbia contribuito agli input analitici EA.

Accettazione: niente false ambiguità da ghost inattivi; ambiguità attive o contesto
divergente devono essere rifiutati. Il B v6, tutto UDP nell'analisi, non soddisfa
questa validazione. Non forzare nomi o maschere del provider reale.

## C — passaggio UDP → Swofty-only senza riavvio app

- Dopo una cattura EA, terminare intenzionalmente quel percorso e usare solo Live.
- Durante il silenzio EA verificare contesto trattenuto; nessun incollaggio automatico.
  Se zero frame e Live in ingresso, dopo 5 s deve apparire il messaggio appropriato.
- Stop & Save, attendere il salvataggio, Reset acquisition, nuova registrazione.
  Verificare nuova epoca, sorgente analitica Swofty e crescita dei frame salvati.
- Riattivare EA in una prova distinta: cambio osservabile del contesto, nessuna
  statistica o reference appartenente alla sessione precedente.

Accettazione: reset senza riavvio dell'app e senza modifica porte, nessuna perdita
di file; cattura prima del reset eventualmente Empty, dichiarata esplicitamente.

## C2 — Swofty-only da avvio a freddo

- Zero datagrammi UDP nella finestra osservata; annotare circuito e lunghezza.
- Preparazione, almeno tre passaggi completi sul traguardo, pausa e ritorno garage.
- Verificare confini pendenti e risolti entro limiti; timer/previous misurati,
  niente duplicati o tempi assegnati al giro sbagliato. Giro in corso resta distinto.

Accettazione: completamenti osservati Provisional e segmenti coerenti disponibili.
Senza clock comparabile, History o identità stabile non sono attesi Confirmed,
ripresa pausa verificata o reference confermato. Nessun dato mancante completato.

## C3 — Swofty-only sul circuito di A/B

- Ripetere C2 sullo stesso circuito verificato nelle note/video. Confrontare
  lunghezza osservata, campi disponibili e completamenti, non soltanto il nome.
- Distinguere inattività, numero chiamate interrupt ed episodi/durata. Garage/box
  e avvio parziale devono restare esclusi. Il vecchio C2 da 4294 m era un altro
  circuito: l'ipotesi IMP-008 è ritirata, non va riaperta da quel confronto.

## Interruzioni, Automatic e durata

- Manual Start/Stop ravvicinati, export, chiusura normale con coda attiva e nuova
  sessione. Automatic: pausa lunga, fine sessione e cambio contesto. Annotare
  timeout e pause senza contesto: l'assenza di evidenza resta un limite.
- Perdita effettiva provider/rete e ripresa; non confondere con pausa verificata.
- Sessione di almeno 45 minuti, rotazione segmenti e budget. Controllare frame,
  datagrammi, coda/perdite, errori, ordine/checksum, ultimo segmento e manifest.
- Online: consenso/restrizioni e disponibilità fisica per avversario. Nessuna
  inferenza di consenso o canale da valori zero o dalla telemetria del player.

## Prestazioni in gioco

Usare benchmark integrato o replay ripetibile, identiche grafica, risoluzione,
auto/pista, meteo e limite FPS. Stesso strumento di misura scelto dal giocatore;
salvare traccia frametime e almeno tre ripetizioni per condizione. Confrontare
app chiusa, overlay senza recorder, overlay+RIE+recorder; ripetere UDP, Mixed
effettivo e Swofty-only. Alternare l'ordine per ridurre effetti di warmup.

Riportare FPS medio, 1% low, distribuzione frametime/p95/p99, CPU/memoria app,
latenze queue/analisi/recorder con numero campioni, perdite e throughput. Se una
metrica non è stata misurata, indicare NOT_MEASURED. Gli smoke sintetici sul
desktop non certificano FPS o assenza di stutter nel gioco.

## Chiusura del gate

Confrontare ogni requisito con note/video indipendenti e parità completa v7;
archiviare difetti residui e limiti per modalità. Nessun numero target ottenuto
allargando tolleranze o cancellando rifiuti. Aggiornare il gate solo con evidenza
reale della build identificata. La Fase 2 richiede poi una nuova autorizzazione.
