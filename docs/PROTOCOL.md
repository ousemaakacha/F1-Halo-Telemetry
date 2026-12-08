# Contratto UDP 2025 / 2026 e Swofty

Consultazione: **5 novembre 2026**. Pagina EA versione 11.0. Revisione più recente
allegata: **Data Output from F1 25 2026 Season Pack (Season 8), v1.2**.
La v1.2 aggiunge identificatori piloti F2 per lo Sports Update; i pacchetti usati
qui restano versione 1.

- [Pagina EA con revisioni](https://forums.ea.com/blog/f1-games-game-info-hub-en/ea-sports%E2%84%A2-f1%C2%AE25-2026-season-pack-udp-specification/12187347)
- [PDF ufficiale Season 8 v1.2](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/10/Data%20Output%20from%20F1%2025%202026%20Season%20Pack%20%28Season%208%29.pdf)
- [Strutture C++ ufficiali](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/8/2026%20Season%20Pack%20Telemetry%20Output%20Structures%20%281%29.txt)

SHA256 dei file consultati, conservati localmente nella cache e non redistribuiti:

```text
PDF  3F38858C3CA65B2FAA55A90A35277DD2767BB9CEA2911E741B61B370A39365AE
TXT  4F97867924F5F13F11B7FDE6EB84CCB3AEFCAF69062424BC077E387090647C72
```

## F1 25 e Swofty — 28 novembre 2026

Il layout viene scelto da `packetFormat` (2025 o 2026), mantenuto anche
nell'header dello snapshot e nel JSON diagnostico (`udp_format`). Non dipende
da `gameYear`, dai nomi delle mod o da una preferenza da configurare nell'app.
Un cambio formato azzera i valori e i riferimenti della sorgente precedente.

Riferimenti aggiuntivi verificati:

- [Strutture F1 25 ufficiali EA](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/5/F1%2025%20Telemetry%20Output%20Structures.txt)
- [Telemetria Swofty e pacchetto Track](https://f1.swofty.net/reference/std/telemetry.html)

| ID | Pacchetto | Byte 2025 | Byte 2026 | Stride 2025 / 2026 |
| ---: | --- | ---: | ---: | --- |
| 0 | Motion | 1349 | 1325 | 60 / 54 |
| 1 | Session | 753 | 926 | — |
| 2 | Lap Data | 1285 | 1399 | 57 / 57 |
| 3 | Event | 45 | 45 | — |
| 4 | Participants | 1284 | 1470 | 57 / 60 |
| 5 | Car Setup | 1133 | 1233 | 50 / 50 |
| 6 | Car Telemetry | 1352 | 1448 | 60 / 59 |
| 7 | Car Status | 1239 | 1445 | 55 / 59 |
| 10 | Car Damage | 1041 | 1133 | 46 / 46 |
| 11 | Session History | 1460 | 1460 | 14 per giro |
| 13 | MotionEx | 273 | 273 | vettura locale |
| 16 | Car Telemetry 2 | assente | 269 | — / 10 |
| 200 | Swofty Track | 98 | 98 se presente | — |

## Estensione RIE v2 — 7 dicembre 2026

Verificati nuovamente gli allegati ufficiali 2025/2026 sopra collegati. Il parser
legge ora steering (offset locale 6), pressioni (2025: 40; 2026: 39), fuel in
tank/capacità (Status 5/9), TC/ABS, mescola effettiva ed età gomme. Motion conserva
velocità mondo e yaw/pitch/roll; i float G 2025 diventano assi laterale/verticale/
longitudinale dichiarati. Gli Int16 G 2026 restano nativi perché la scala non è
specificata nelle strutture consultate: non sono promossi automaticamente a g.

Setup ID 5 e MotionEx ID 13 applicano dimensione/versione esatta e validazione
numerica. Le ruote seguono RL, RR, FL, FR. Wheel speed conserva l'unità nativa
non specificata, slip ratio e slip angle/rad restano distinti, velocità angolare
in rad/s. History esporta tutti i record completati e relativi flag, mantenendo
il riassunto legacy per il TT HUD. Numeri best lap inutilizzati `199` non sono
indici. Source/state e renderer restano separati dal modello RIE.

Regressioni con buffer costruiti indipendentemente da `demo::encode` verificano
stride, ultimo slot, troncamenti, versioni, setup/MotionEx e G/orientamento nei
due formati. Replay raw e replay normalizzato hanno portate differenti:
[RIE_VALIDATION](RIE_VALIDATION.md).

Gli array 2025 contengono **22** slot; quelli 2026 **24**. Le strutture
interne mantengono 24 slot e azzerano quelli non trasmessi. Indici giocatore,
History, OVTK e numero partecipanti sono validati rispetto al formato ricevuto.
Lunghezza e versione vengono verificate prima di qualsiasi accesso al corpo.

In Car Status 2025 `ersDeployedThisLap` è a offset 50 e `networkPaused` a 54.
Il limite di recupero non è trasmesso: il valore interno zero indica dato
non disponibile, e l'HUD non calcola una percentuale su quel limite. Gli
altri offset Car Status letti coincidono con il 2026. In Participants 2025
il nome UTF-8 inizia a offset 7 nel record, contro 10 nel 2026; gli ID di
team/pilota aggiunti o riscritti da Swofty non sostituiscono il nome trasmesso.

Swofty Track versione 1 usa l'header da 29 byte della Session corrispondente:
`u32 id` a 29, `u8 game_id` a 33 e chiave UTF-8 terminata NUL da 64 byte a 34.
Sono accettati ID almeno 256 e chiavi non vuote nella forma `addon/circuito`.
Il padding dopo il NUL viene azzerato. Lo snapshot conserva l'identità per
sessione; duplicati e metadati precedenti alla Session corrente non la cambiano.
Il contatore `per_packet[17]` del JSON diagnostico corrisponde all'ID 200.

Un cambio identità azzera le tracce TT e la distanza giro; la ripetizione
della stessa identità le conserva. I circuiti aggiunti non usano le mappe
curve dei tracciati originali. ID sconosciuti vengono ignorati senza
interrompere gli altri pacchetti. Questo percorso UDP resta indipendente da Swofty.
Il nuovo provider Shared Memory, l'addon opzionale e i limiti senza UDP sono
descritti nella [matrice multi-sorgente](SWOFTY.md).

Le sezioni successive dettagliano gli offset del formato **2026** già verificato.

## Radar Motion — 29 novembre 2026

Verificati i TXT ufficiali EA 2025/2026 collegati sopra e l'appendice team del
PDF Season 8 v1.2. Motion ID **0**, versione **1**, contiene tutte le vetture:
header 29 byte + 22 record da 60 byte (2025), oppure 24 da 54 byte (2026).
La differenza di stride deriva dai G-force quantizzati nel 2026; i campi usati
dal radar conservano gli stessi offset relativi al record:

| Campo | Offset | Tipo |
| --- | ---: | --- |
| worldPosition X/Y/Z | 0 / 4 / 8 | f32, metri |
| worldForwardDir X/Y/Z | 24 / 26 / 28 | i16 / 32767 |
| worldRightDir X/Y/Z | 30 / 32 / 34 | i16 / 32767 |

La posizione relativa è la differenza fra coordinate globali nello stesso
pacchetto, proiettata sugli assi locali XZ del giocatore, normalizzati e resi
ortogonali sul piano. Destra positiva, avanti positivo (verso l'alto sullo
schermo). Anche la rotazione del simbolo avversario viene da worldForwardDir.
Non si usano velocità, distacchi, tempi o posizione in classifica.

Lap Data conserva per ogni slot una maschera valida quando resultStatus=2 e
driverStatus=1–4. Motion e maschera devono entrambi essere recenti entro 500 ms,
in un contesto locale on_track. Coordinate non finite o fuori ±1.000.000 m
scartano il record; se è il giocatore il pacchetto viene respinto. Assi locali
degeneri non producono contatti. Esclusi giocatore, slot inattivi, garage,
distanze oltre il raggio e dislivelli maggiori di 5 m. Un Motion o Lap Data
malformato invalida subito i rispettivi dati radar. UID, sorgente, formato,
flashback, riavvio e fine sessione seguono gli azzeramenti esistenti.

Participants aggiunge teamId a offset 3 (u8, 2025) o 5 (u16, 2026).
numColours è a 44 / 47; il primo RGB di liveryColours a 45 / 48.
Gli ID F1 0–9, 185–194 e 476–486 usano una palette di scuderia; Audi 485 e
Cadillac 486 sono distinti. Team sconosciuti usano il primo RGB valido e
leggibile, oppure una palette stabile per slot. I metadati scadono dopo 10 s
senza interrompere le coordinate o gli altri HUD.

Motion è trasmesso dal gioco durante il controllo locale, alla frequenza UDP
selezionata. In assenza di questo pacchetto il radar indica attesa, senza dati
sintetici di ripiego. La Demo esplicita aggiunge Motion e due contatti simulati.
Il JSON diagnostico comprende età Motion, numero contatti, raggio, volume e
l'eventuale errore del backend audio.

## Sorpassi OVTK

Nel pacchetto Event da 45 byte, `OVTK` occupa gli offset assoluti 29–32.
`overtakingVehicleIdx` si trova a 33 e `beingOvertakenVehicleIdx` a 34;
gli indici devono essere distinti e compresi fra 0 e 23.
Fonte: [strutture ufficiali EA](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/8/2026%20Season%20Pack%20Telemetry%20Output%20Structures%20%281%29.txt).

L'app applica lo scambio soltanto a vetture attive con posizioni adiacenti,
numero giro uguale e dati recenti. Le identità aggiornate sono pubblicate
senza attendere un altro Lap Data; i nuovi distacchi restano assenti finché
non arrivano intervalli associati alle stesse auto. La classifica confermata
da Lap Data sostituisce l'anticipo, che scade comunque dopo 500 ms.
Duplicati, dati ambigui, doppiaggi e sdoppiaggi non producono scambi di posizione.

## Header

29 byte, packed, Little Endian. Nessun cast a strutture packed in Rust.

| Campo | Offset byte | Tipo |
| --- | ---: | --- |
| packetFormat | 0 | u16, 2025 o 2026 |
| gameYear / major / minor | 2 / 3 / 4 | u8 |
| packetVersion / packetId | 5 / 6 | u8 |
| sessionUID | 7 | u64 |
| sessionTime | 15 | f32, secondi |
| frameIdentifier | 19 | u32 |
| overallFrameIdentifier | 23 | u32 |
| playerCarIndex / secondaryPlayerCarIndex | 27 / 28 | u8 |

Il PDF mostra gameYear 25 nell'esempio, mentre il TXT mostra 26. La selezione
del layout binario usa packetFormat e packetVersion; non viene dedotto dall'anno.
Player 255 non indicizza gli array e viene ignorato. Indici 24–254 sono invalidi
nel formato 2026; nel 2025 sono invalidi 22–254.

## Pacchetti letti

| ID | Pacchetto | Byte | Stride vettura | Frequenza documentata |
| ---: | --- | ---: | ---: | --- |
| 0 | Motion | 1325 | 54 | Menu |
| 1 | Session | 926 | — | 2 Hz |
| 2 | Lap Data | 1399 | 57 | Menu |
| 3 | Event | 45 | — | Eventi |
| 4 | Participants | 1470 | 60 | Ogni 5 s |
| 6 | Car Telemetry | 1448 | 59 | Menu |
| 7 | Car Status | 1445 | 59 | Menu |
| 10 | Car Damage | 1133 | 46 | 10 Hz nel capitolo specifico |
| 11 | Session History | 1460 | 14 per giro | 20 Hz complessivi, vetture a rotazione |
| 16 | Car Telemetry 2 | 269 | 10 | Menu |

Per gli ID letti vengono verificate versione 1 e lunghezza esatta, compresi i
campi finali non visualizzati. Le altre categorie non modificano lo snapshot.
Gli array contengono 24 slot. Il parser legge la vettura locale e, in Lap Data,
posizione e intervallo della vettura subito dietro in classifica.
Per le gomme di f1 tv acquisisce anche `visualTyreCompound` da tutti i 24
record di Car Status, associandolo all'indice dell'auto davanti o dietro.
Lap Data conserva inoltre posizione e numero giro dei 24 slot, usati per
validare gli scambi di posizione notificati dagli eventi di sorpasso.

Offset relativi all'inizio del record vettura:

| Pacchetto | Campi usati e offset |
| --- | --- |
| Car Telemetry | speed u16=0; throttle f32=2; brake f32=10; gear i8=15; RPM u16=16; rev%=19; LED u16=20; surface[4] u8=30; inner[4] u8=34 |
| Car Status | fuelRemainingLaps f32=13 (margine MFD con segno); maxRPM u16=17; visualTyreCompound u8=26 (tutti gli slot); ERS energy f32=37; deployment u8=41; harvested MGU-K f32=42; harvest limit f32=50; deployed energy f32=54; networkPaused u8=58 |
| Car Damage | wear[4] f32=0,4,8,12 |
| Car Telemetry 2 | aeroMode u8=0; aeroAvailable u8=1; aeroDistance u16=2; overtakeAvailable u8=4; overtakeActive u8=5; overtakeDistance u16=6; regulations2026 u8=8 |
| Lap Data | deltaToCarInFrontMSPart u16=14; deltaToCarInFrontMinutesPart u8=16; carPosition u8=32; currentLapNum u8=33; driverStatus u8=44; resultStatus u8=45 |

Le mescole visuali F1 usano 16=Soft, 17=Medium, 18=Hard, 8=Wet e
7=Intermediate. La lettura riguarda la gomma montata e non usa il composto
assoluto C0–C6 a offset 25. Il dato segue la validità di Car Status (500 ms),
la pausa e gli azzeramenti di sessione/sorgente; i codici non riconosciuti
non vengono convertiti in una mescola presunta. I nomi e gli indici degli
avversari mantengono le proprie regole di validità.

Per il distacco posteriore si cerca nello stesso pacchetto la vettura attiva
(`resultStatus == 2`) con `carPosition == posizioneLocale + 1`. L'intervallo è
`minuti × 60000 + millisecondi`, in interi u32; la parte millisecondi deve essere
inferiore a 60000. Non si usa il delta anteriore della vettura locale, né la
posizione nell'array. Posizione locale assente o ultima, giocatore non attivo e
assenza di un inseguitore attivo producono un valore assente. Il dato live scade
dopo 500 ms e viene invalidato con gli altri campi al cambio timeline/sorgente.

Shift usa anche `deltaToCarInFront` della vettura locale per il distacco
anteriore, soltanto se esiste un'unica auto attiva nella posizione precedente.
Per entrambi i nuovi indicatori vengono conservati gli indici delle auto
adiacenti; garage, posizioni ambigue e intervalli invalidi non producono un
valore. La lettura anteriore non valida non altera il distacco posteriore
preesistente. Un Lap Data malformato azzera invece i soli nuovi indicatori e
il loro storico. Nessun valore mancante viene interpretato come zero.

L'andamento di Shift richiede campioni accettati della stessa auto per almeno
un secondo di `sessionTime` e di ricezione monotona. Il tempo di gioco deve
avanzare a ogni campione e nessun intervallo, di gioco o di ricezione, può
superare 500 ms. Si confrontano i millisecondi con una soglia di 50 ms: il
distacco diminuisce o aumenta; altrimenti il segno resta neutro. Assenza di
campioni, cambio auto, pausa, spettatore, cambio sessione/sorgente, riavvio,
flashback e fine sessione azzerano lo storico. Questi indicatori non usano
velocità, distanza o tempi sul giro per stimare i distacchi.

Session History usa offset assoluti: `carIdx` u8=29, `numLaps` u8=30,
`numTyreStints` u8=31, numeri dei giri migliori u8=32–35. I record dei giri
iniziano a 36 e hanno stride 14: tempo u32 a offset 0 e validità u8 a offset 13.
Il bit 0 identifica un giro valido. `numLaps` comprende il giro parziale corrente,
che viene escluso dal confronto. Si accettano soltanto la vettura locale,
massimo 100 record e 8 stint; conteggi e flag riservati sono validati. I numeri
dei giri migliori non vengono usati come indici degli array locali e non
invalidano i record: una cattura TT reale riporta `199` in questi campi.
Non viene attribuito un significato speciale a tale valore. Il caso è coperto
dai test dei formati 2025 e 2026. Il confronto storico resta disponibile nel modello dati; gli HUD
mostrano il distacco posteriore da Lap Data, indipendente dalla validità del giro.

Session usa totalLaps a offset corpo 3, sessionType a offset corpo 6, formula a offset corpo 8,
gamePaused a offset corpo 14 e isSpectating a offset corpo 15.
TURN legge anche `trackId` i8 a offset corpo 7 (`-1` sconosciuto) e
`trackLength` u16 a offset corpo 4. Lap Data fornisce `lapDistance` f32 a offset
20 e `pitStatus` u8 a offset 34 del record locale. La distanza viene conservata
indipendentemente dalla validità dei tempi di settore; NaN e infiniti non
producono una lettura. Il numero curva non è presente nel protocollo:
viene ricavato dalle [mappe locali](TURNS.md), con Session entro 2 s e Lap Data
entro 500 ms. Box, pausa, spettatore e contesto inattivo non producono TURN.
Il cambio circuito o lunghezza invalida la distanza precedente; cambi
sessione, sorgente e timeline seguono gli azzeramenti dello snapshot.
Il contatore di f1 tv mostra solo currentLapNum della vettura locale
(offset 33 del record Lap Data), per esempio **LAP 1** e **LAP 2**.
Richiede il contesto attivo in pista, Session fresco entro 2 s e giro corrente
entro 500 ms. Zero o giro assente producono **LAP --**; totalLaps non è richiesto.
La visibilità automatica richiede sessionType 1–18 (prove libere, qualifiche,
Sprint Shootout, gare e Time Trial), nessuna pausa/spettatore, resultStatus 2 e
driverStatus 1–4 della vettura locale. driverStatus 0 indica il garage;
valori maggiori di 4 e booleani diversi da 0/1 vengono respinti.
Session scade dopo 2 s (invio documentato 2 Hz), Lap Data e Car Telemetry dopo
500 ms. Dati assenti, scaduti, cambio UID, riavvio, flashback e Session End
non mantengono visibili gli HUD. Il controllo non usa la velocità.
I flag di pausa UDP sono documentati per il gioco in rete: quando il gioco
offline sospende l'invio nei menu, la scadenza dei dati nasconde gli HUD.
Demo ed Edit Mode bypassano il rilevamento della sessione; visibilità manuale
globale, preferenze dei singoli HUD e occultamento Halo per visuale restano
maschere indipendenti. Lo stato automatico non viene salvato nelle preferenze.

Il carburante usa direttamente `m_fuelRemainingLaps`, il valore del MFD:
non viene sottratta di nuovo la distanza gara. Sono ammessi valori negativi
finiti. Straight Mode usa prima `activeAeroMode` per **SM ON**, poi
`activeAeroAvailable` per **SM READY**; altrimenti mostra **SM OFF** con
`activeAeroActivationDistance` soltanto se maggiore di zero. Zero significa
assenza di una distanza di attivazione, non conferma di ingresso in zona.
f1 tv mostra il residuo per giro RECHARGE usando
`max(0, ersHarvestLimitPerLap - ersHarvestedThisLapMGUK)` e DEPLOY usando
`max(0, DeployLimitMGUK - ersDeployedThisLap)`. Quest'ultimo limite proviene
dai file del gioco, selezionato per stagione e uniforme tra le vetture.
I contatori UDP si azzerano a ogni giro; non vengono integrati localmente.
I nuovi valori usati dal parser devono essere finiti e non negativi. MGU-H
a offset 46 non viene sottratto dal budget MGU-K. Una capacità batteria di
4 MJ non viene usata come limite del giro.
Participants legge numActiveCars a offset assoluto 29. Non presume che gli slot
validi siano contigui: l'attività locale è verificata con resultStatus.
Per f1 tv conserva anche i nomi UTF-8: record Participants a offset assoluto
30, stride 60, nome a offset record 10, massimo 32 byte. Ogni nome viene
terminato al primo NUL; UTF-8 non valido e caratteri di controllo non vengono
mostrati. I nomi scadono dopo dieci secondi e si azzerano con il resto dello
snapshot ai cambi di sessione, sorgente e timeline. La posizione locale viene
letta da Lap Data +32. Le identità degli avversari davanti e dietro vengono
conservate dalla selezione univoca di auto attive già usata da Shift per i
due distacchi. f1 tv associa ciascun nome al relativo intervallo dello stesso
Lap Data. Dati scaduti, avversari assenti o ambigui, pausa e cambi di timeline
svuotano i due abbinamenti; non viene sostituito un avversario con il pilota locale.

## Ordinamento e validità

### Cronometraggio Time Trial di f1 tv

Si riusano Session, Lap Data e Session History del pilota `playerCarIndex`.
Session +4 fornisce `trackLength` (u16); `sessionType == 18` seleziona TT.
Gli offset nel record Lap Data sono: ultimo tempo u32 +0, tempo corrente u32
+4, S1 u16/u8 +8/+10, S2 u16/u8 +11/+13, distanza f32 +20, settore u8 +36
e giro invalidato u8 +37. I settori combinano minuti × 60000 e millisecondi;
zero in un settore non ancora concluso indica dato assente. Distanza non finita,
settore oltre 2, flag diverso da 0/1 e parti millisecondi oltre 59999 invalidano
soltanto il cronometraggio TT, conservando i dati gara dello stesso pacchetto.

Il thread UDP registra coppie distanza/tempo della vettura locale. Il delta
confronta tempi alla stessa distanza, interpolando linearmente soltanto fra
campioni della traccia acquisita; non estrapola oltre gli estremi. Non integra
velocità, non usa gap di gara come delta e non costruisce tracce da tempi totali
o settori. Si conserva un limite di 65536 campioni per traccia. Un giro parziale,
interrotto per oltre 500 ms, con distanza in retromarcia, settori mancanti o
invalidazione osservata non può diventare riferimento. La validità è cumulativa
per tutto il giro. Il passaggio al traguardo usa il reset tempo/distanza da S3
a S1 e `lastLapTimeInMS`; è supportato anche con numero giro TT invariato.
S3 concluso è il tempo ufficiale del giro meno S1 e S2. Il settore in corso
usa il cronometro meno i settori conclusi; lo split comparativo appare soltanto
dopo aver completato il settore.

Session History conserva il miglior tempo valido noto anche quando la sua
traccia non è disponibile. Se questo tempo è migliore della traccia registrata,
dal giro seguente il delta resta indisponibile. Lo storico scarta anche una
traccia contraddetta dalla validità ufficiale, per esempio dopo la perdita
dell'ultimo pacchetto di invalidazione. In tal caso non viene sostituito il
riferimento nel mezzo del giro. Pausa/spettatore e scadenza dei dati nascondono
i valori; reset, Session Start/End, cambio UID/pilota/sorgente e riavvio
svuotano il cronometraggio. Il flashback conserva i giri validi completi e il
miglior tempo noto, interrompendo soltanto la traccia corrente. L'indice interno
dei giri viene conservato durante le interruzioni: uno storico tardivo non deve
invalidare una nuova traccia quando il numero giro UDP del TT resta invariato.
La selezione manuale del pannello usa
epoca sorgente e generazione sessione; il flashback mantiene tale selezione.

### Avvisi temporanei Shift e f1 tv

Campi verificati nelle strutture EA 2026 già conservate nella cache locale:

| Avviso | Fonte e offset | Interpretazione e validità |
| --- | --- | --- |
| Bandiere locali | Car Status, record vettura +28, i8 | -1 sconosciuto; 0 nessuna; 1 verde; 2 blu; 3 gialla. Altri valori restano sconosciuti. TTL 500 ms. |
| SC/VSC | Session, corpo +124 | 0 assente; 1 SC; 2 VSC; 3 giro di formazione, che non genera un falso SC. TTL 2 s. |
| Penalità e warning | Lap Data locale, record +38/+39/+41/+42 | Secondi di penalità accumulati, warning totali, DT e stop-go non scontati. Solo gli aumenti rispetto a un campione entro 500 ms generano nuove notifiche. |
| Rossa/scacchi | Event, codice a offset assoluto 29 | `RDFL` e `CHQF`: notifiche puntuali ufficiali, con identità tipo/frame e ricezione monotona. Eventi anteriori all'header corrente vengono ignorati. |

Il delta dei secondi di penalità è un incremento del contatore ricevuto, non
una stima del tempo ancora da scontare né l'identificazione di una specifica
infrazione. I totali iniziali e quelli ricevuti dopo un'interruzione vengono
usati come base, senza annunciarli come nuovi eventi. Un contatore che diminuisce
invalida le notifiche relative, senza ricostruire cause non trasmesse.

Ogni avviso dura al massimo cinque secondi dal cambiamento, senza rinnovo sui
pacchetti uguali; cessa prima se il suo stato termina o il dato diventa
sconosciuto/scaduto. Gli avvisi hanno priorità di sicurezza e non lampeggiano.
Campioni di Status/Lap più vecchi di 500 ms nel tempo di gioco rispetto
all'header corrente, o Session più vecchie di 2 s, non generano notifiche.
Il banner richiede la normale condizione di guida attiva: non modifica la
visibilità degli HUD in pausa, garage, spettatore o a fine sessione.

Limiti: Car Damage è attualmente decodificato soltanto per l'usura gomme;
non si inferiscono danni ai componenti o collisioni dall'usura. I dettagli
di `PENA` e `SCAR` non sono decodificati: non si mostrano cause delle penalità,
annunci SC di rientro o ripartenza. `RCWN` indica il vincitore, non un warning.
`m_vehicleFIAFlags` non codifica la bandiera rossa; questa usa soltanto `RDFL`.
La rossa/scacchi è una notifica dell'evento ricevuto, non uno stato persistente
ricostruito oltre i cinque secondi. Un successivo verde invalida la notifica
rossa. La Demo non genera automaticamente avvisi fittizi.

### Sequenza dei pacchetti

Il contatore overall viene confrontato separatamente per tipo di pacchetto,
con aritmetica seriale wrapping u32. Pacchetti di categorie diverse con lo stesso
frame sono accettati. Duplicati e riordini non sostituiscono i valori recenti.
Il reset di frame/sessionTime con overall crescente indica un flashback e
invalida i dati delle altre categorie prima di applicare la nuova timeline.
Il cambio UID svuota lo stato; vengono ricordati gli ultimi otto UID ritirati.
Un reset dei contatori con lo stesso UID dopo oltre 2 s di silenzio è trattato
come riavvio. Session End invalida i dati; Session Start consente la ripresa.

Sono respinti float non finiti, comandi pedali fuori 0–1, usura fuori 0–100,
booleani non validi, marce fuori R/N/1–8, bit LED riservato 15 e lunghezze errate.
Il parser non esegue allocazioni e non contiene codice unsafe.

Gli input dei test sono fixture binarie indipendenti e pacchetti sintetici.
Non sono catture provenienti da una sessione reale di F1 25.
