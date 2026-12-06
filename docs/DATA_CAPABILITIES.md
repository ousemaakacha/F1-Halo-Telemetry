# Matrice delle capacità RIE

Stato iniziale verificato il 6 dicembre 2026. La matrice completa delle sorgenti è in [SWOFTY.md](SWOFTY.md).

| Dato | UDP 2025 | UDP 2026 | Swofty Live nel modello attuale | Uso iniziale |
|---|---|---|---|---|
| Velocità, pedali, marcia, RPM | Disponibili | Disponibili | Condizionati alle maschere | Tracce spaziali |
| Cronometro e invalidità giro | Disponibili | Disponibili | Non normalizzati dal bridge attuale | Ammissione dei giri |
| Distanza e giro | Disponibili | Disponibili | Condizionati alle maschere | Allineamento |
| Coordinate reali | Motion | Motion | Solo se effettivamente disponibili | Traiettoria percorsa |
| Sessione, pausa, spettatore | Disponibili | Disponibili | Condizionati ai gruppi verificati | Esclusioni |
| Circuito moddato stabile | Packet 200, se presente | Packet 200, se presente | Nome non equivale a identità stabile | Separazione contesti |
| ERS, fuel, gomme, danni | Modello HUD esistente | Modello HUD esistente | Copertura parziale | Conservati anche nei raw UDP |
| Sterzo, accelerazioni, setup, meteo completo | Nel protocollo, non tutti nel modello | Nel protocollo, non tutti nel modello | Copertura da verificare | Ampliamento successivo |
| Centro pista, aderenza, causa fisica degli errori | Non misurati direttamente | Non misurati direttamente | Non garantiti | Nessuna diagnosi inventata |

Il percorso Swofty senza cronometro/invalidità viene acquisito ma non produce riferimenti affidabili. La fusione non rende uguali i frame delle due sorgenti: i canali mantengono provenienza e controlli di allineamento.
