# f1 tv

Modello Halo nativo Direct2D con gli indicatori del riferimento McLaren e
geometria simmetrica basata sulle curve di Shift. Si seleziona in
**Halo & layout → Halo model → f1 tv → Apply and save**.

![Anteprima nativa con dati simulati](../artifacts/f1-tv-preview.png)

Arco bianco e quadrante condividono il centro della finestra Halo. Le ali
usano lo stesso raggio di Shift, estremi speculari, spessore e cornici uguali.
I due riquadri laterali hanno altezza di 80 unità, ridotta del 20% rispetto
alla versione precedente. Margini e righe sono riallineati senza ridurre
dimensione o proporzioni dei testi.
Entrambi i riquadri sono rialzati di 20 unità insieme al proprio contenuto,
con uno spostamento identico sui due lati e spazio libero sotto l'arco bianco.
Testi, divisori e barra RPM seguono la medesima curvatura. La classifica ha
due righe equidistanti con sigle pilota di tre lettere.
A destra, GEARS, numeri delle marce, barra e didascalia RPM hanno
quattro righe dedicate, con margini separati.

Nello spazio sotto l'arco bianco, a sinistra del quadrante, il contatore
**LAP 1**, **LAP 2**, ecc. segue la curvatura dell'arco e mostra solo il giro
corrente della vettura locale da Lap Data. Non richiede il totale giri
di Session. Quando il giro manca, vale zero o scade, mostra **LAP --** in grigio.
Il contatore richiede una sessione attiva in pista.

Sotto il quadrante, l'indicatore delle penalità è orizzontale e centrato
sullo stesso asse dell'Halo e della batteria. Il fondo rimane completamente
opaco anche con **Background %** dell'Halo a zero. Il testo usa lo stesso font
e la stessa scala della percentuale batteria; la cornice è alta 18 unità,
come la batteria, e larga 64 unità con una singola penalità.
La miniatura usa la bandiera bianconera dell'immagine fornita, affiancata dal totale
in secondi (**+5s**), **DT** (Drive Through) e **S/G** (Stop & Go). Più tipi di
sanzione possono apparire insieme; DT e S/G multipli riportano il conteggio.
La cornice si adatta al numero di valori mantenendo il centro e l'altezza.
Gli avvisi temporanei e la scritta Demo occupano righe separate quando presenti.

![Indicatore penalità sotto il quadrante](../artifacts/penalty-5s.png)

L'indicatore appare solo con penalità residue, resta oltre i cinque secondi
degli avvisi e si aggiorna dai totali locali di Lap Data. Il gioco determina
quando una penalità viene scontata o rimossa, anche durante SC/VSC o ai box:
l'ingresso della Safety Car da solo non cancella nulla. Zero penalità, fine gara
e Time Trial nascondono l'indicatore. Pausa e dati di guida scaduti lo nascondono
senza dimenticare il totale; al ritorno dei dati riprende. Cambio sessione,
sorgente, circuito, riavvio e flashback azzerano i dati conservati.

Il quadrante mostra km/h e mph, convertiti dalla stessa velocità UDP.
La scritta centrale indica la modalità ERS ricevuta: **NONE**, **MEDIUM**,
**HOTLAP** o **BOOST**. OVERTAKE si evidenzia quando disponibile o attivo.
La batteria, centrata sul quadrante compreso il terminale laterale, mostra
la percentuale al posto del fulmine. La percentuale usa la capacità nominale
letta dal gioco; senza capacità o status valido mostra `--%`.

Una fascia sotto il quadrante mostra gli avvisi di gara: bandiere gialla,
verde, blu, rossa e a scacchi, Safety Car/VSC, penalità e warning ufficiali.
Usa gli stessi dati, colori, priorità e durata di Shift: al massimo cinque
secondi, con rimozione anticipata per stato terminato, dati scaduti o pausa.
Resta separata dalla batteria, dagli altri indicatori e dalla scritta Demo.
Senza un avviso valido la fascia non viene disegnata.

Le fasce **RCH** (recharge) e **DPL** (deploy) seguono il cerchio e affiancano undici segmenti per
ciascun pedale, con le etichette **BRK** e **THR**. Il riempimento blu indica
la quota ancora disponibile nel giro, senza valori numerici in MJ.
Le due sigle sono centrate nei contenitori, su una sola riga
con spaziatura naturale. RCH sottrae l'energia MGU-K già raccolta dal limite UDP
del giro, che può cambiare durante la sessione. DPL sottrae l'energia
già usata dal limite nominale `DeployLimitMGUK` letto dai file installati.
Capacità batteria e limiti per giro sono denominatori distinti. Al reset dei
contatori UDP nel nuovo giro, le fasce tornano piene. Il residuo non scende
sotto zero; dati mancanti o scaduti lasciano il riempimento spento e la sigla attenuata.
Il pedale acceleratore usa il verde menta del riferimento quando il colore
globale è quello predefinito; un colore personalizzato viene rispettato.

Il pannello sinistro mostra l'auto immediatamente davanti nella riga superiore
e quella immediatamente dietro nella riga inferiore. Ciascuna riga contiene
posizione in classifica, sigla pilota, gomma montata e distacco dalla propria
vettura in una colonna dedicata, per esempio **1.234s**. Le sigle vengono
ricavate dai nomi di Participants, per esempio **NOR**, **LEC** e **VER**;
nome completo e accenti latini sono gestiti, insieme alle eccezioni
**MSC/RSC**, **DEV** e **ZHO**. Per gli altri nomi si usano fino a tre caratteri
alfanumerici dell'ultima parola, in maiuscolo. Le
posizioni, identità degli avversari e intervalli provengono da Lap Data.
La gomma usa il modello **B**, a doppio anello: **S rossa**, **M gialla**,
**H bianca**, **W blu** e **I verde**. La lettera è centrata sul simbolo e
segue l'inclinazione del pannello. Le sigle mantengono dimensione e posizione
dei caratteri e rimangono distanziate dall'icona prima del divisore del gap.
La mescola visuale proviene da Car Status per l'indice dell'avversario:
si aggiorna al cambio gomme e al cambio dell'auto davanti o dietro.
Dati assenti, scaduti o codici non supportati mostrano un anello grigio con `?`.
I nomi restano validi dieci secondi
fra gli invii Participants, documentati ogni cinque secondi. Posizioni,
pedali e stati rapidi scadono dopo 500 ms. Nomi vuoti, UTF-8 non valido,
caratteri di controllo e dati assenti producono `--`. Quando si è primi, la riga
superiore mostra posizione **1**, sigla del pilota locale e gomma montata,
letta da Car Status per `playerCarIndex`; il distacco resta `--`. La riga
inferiore resta senza dati quando si è ultimi. I distacchi mostrano tre decimali sotto 100 secondi,
uno sotto 1000 e secondi interi per intervalli maggiori, per mantenere leggibile
la colonna. Un distacco valido di zero viene mostrato come **0.000s**.

L'evento UDP di sorpasso aggiorna subito l'ordine e le identità dei vicini,
riutilizzando nomi e mescole già ricevuti. La selezione dei piloti non dipende
più dalla disponibilità del distacco: un tempo ancora assente lascia `--`
senza nascondere nome e gomma. I tempi precedenti non vengono attribuiti al
nuovo avversario. Un Lap Data ancora precedente al sorpasso non annulla il
cambio; la conferma della classifica ripristina i tempi, con un limite di
500 ms per l'ordine anticipato. Eventi vecchi, posizioni ambigue e vetture su
giri diversi non modificano l'ordine; Lap Data resta il riferimento ordinario.

La colonna dei distacchi occupa lo spazio del precedente riquadro TURN.
ACTIVE AERO mostra due tratti orizzontali in Straight Mode e inclinati in
Corner Mode. I tratti sono allungati del 20% mantenendo centro e spessore interno.
Un bordo colorato di 2 unità logiche circonda singolarmente ciascun tratto, estremità
comprese: verde quando l'aerodinamica è attiva, rosso quando è inattiva.
La sola disponibilità non rende verde il
bordo; dati assenti, scaduti o non applicabili mantengono il bordo spento.
Il pannello destro evidenzia la marcia ricevuta, compresa R. La scritta sotto
la barra mostra i giri attuali per intero, per esempio **RPM 10000**; senza
telemetria valida mostra **RPM --**. La barra resta relativa al limite
effettivo della vettura.

Posizione, scala e trasparenza seguono i normali controlli Halo. L'allineamento
con la vettura richiede una regolazione sulla visuale e sul FOV usati nel gioco.
I profili Halo consentono di conservare tale regolazione per ciascuna visuale.

Il nuovo modello conserva gli altri modelli e il pannello pneumatici corrente.
La modalità Demo rimane identificata con **DEMO · SIMULATED DATA**.

## Ala sinistra Time Trial

La sessione UDP di tipo 18 seleziona automaticamente il pannello TT; gli altri
tipi mantengono il pannello piloti precedente. **F1 TV left panel** nel menu
rapido permette di scegliere Automatic, Race o Time Trial. La forzatura resta
attiva nella sessione corrente, anche dopo pausa, flashback, cambio modello o
applicazione delle impostazioni. Nuova sessione, Session Start/End, riavvio
della sessione o cambio sorgente la riportano ad Automatic; non viene salvata
nel JSON.

TT mostra delta con segno e millesimi, tempo corrente in minuti/secondi/millesimi,
stato VALID/INVALID e tre tempi di settore. Il settore corrente avanza usando
il cronometro ricevuto meno i settori già conclusi; gli split conclusi mostrano
anche il confronto con lo stesso settore del riferimento. Verde indica un
vantaggio, rosso un ritardo o un giro invalidato. Un giro invalidato continua
a mostrare il cronometro e il delta rispetto al riferimento valido.

In modalità TT il mini HUD pneumatici si nasconde automaticamente; Halo e il
radar, se abilitato, restano disponibili. La regola segue il tipo di sessione e la forzatura manuale TT:
selezionare il pannello Race durante una sessione TT mantiene nascoste le gomme.
Tornando a una sessione Race, il mini HUD riprende la visibilità salvata;
la sua preferenza non viene modificata dal cambio di modalità.

Il riferimento è il miglior giro valido di cui l'app ha acquisito una traccia
completa nella **sessione corrente**. Il primo giro valido completo lo attiva;
ogni giro valido più veloce lo aggiorna dal giro successivo. I record delle
sessioni precedenti non partecipano al delta. Un tempo noto senza traccia non
impedisce il confronto con il miglior giro acquisito nella sessione corrente.
Nuova sessione, cambio sorgente e riavvio dell'app azzerano il riferimento;
pausa e rewind conservano i giri validi già acquisiti nella stessa sessione.
Il contatore UDP può avanzare prima o dopo l'azzeramento del cronometro al
traguardo senza scartare la traccia del giro appena concluso o di quello iniziato.

L'archivio dei best TT confermati dalla cronologia resta separato dal delta: i giri
si salvano con scrittura atomica nella cartella `settings.tt-laps` accanto alla
configurazione; una configurazione con altro nome usa il proprio nome seguito
da `.tt-laps`. L'archivio distingue formato UDP, anno gioco, circuito
e lunghezza, formula, team e mescola. I circuiti Swofty distinguono anche ID e
chiave della mod. Demo non accede all'archivio.
I record precedenti mai acquisiti, i rivali e i ghost non forniscono
una traccia completa dal solo tempo finale.
L'identità del riferimento rimane fissa fino al traguardo. Un giro valido migliore
lo sostituisce soltanto all'inizio del giro successivo. Un'invalidazione tardiva
confermata dallo storico elimina il riferimento senza sceglierne un altro
durante il giro in corso.
Se una cronologia successiva invalida un best già salvato nella sessione corrente,
il file viene eliminato o ripristinato al precedente riferimento valido.
File incompleti, incompatibili o incoerenti vengono ignorati; gli errori di lettura
e scrittura compaiono nel JSON diagnostico come `time_trial_reference_error`.

La prima cronologia utile allinea gli indici delle tracce con i giri completati
dal gioco, anche quando il numero giro TT rimane 1. Gli aggiornamenti in ritardo
non invalidano una traccia usando il numero di un altro giro. Il confronto
continua oltre il sesto giro, conservando la stessa regola sui giri invalidi.

**TT · NO VALID REF** segnala l'assenza di un giro valido di riferimento;
**TT · NO LAP TRACE** segnala un miglior tempo noto senza traccia utilizzabile.
In entrambi i casi il delta è `--`. Dati TT mancanti o scaduti mostrano trattini.
In TT entrambe le ali passano da 80 a 104 unità di altezza radiale (+30%),
con gli stessi angoli iniziali e finali: lunghezza uguale e sagome speculari.
Etichette e settori sono più grandi e più distanziati; il pannello destro viene
ricentrato nello spazio aggiunto. Quadrante, pedali e arco superiore restano
fermi. In Race la funzione originale che disegna piloti, nomi, gomme e distacchi
resta invariata. [Anteprima TT](../artifacts/f1-tv-tt-spacious-preview.png).
