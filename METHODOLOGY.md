# Methodology

This dataset separates **factual/structural attribution** (`outlets.tsv`) from **analytical judgment** (`country_tensions.tsv`).

## 1. Outlet Country of Origin (`data/outlets.tsv`)

Each outlet is assigned one primary ISO 3166-1 alpha-2 country code using the following precedence rules:

1. **Primary editorial headquarters & legal registration** (where the newsroom operates and is legally incorporated).
2. **State/public broadcasters:** Assigned to the funding state (e.g., international services funded by a national government map to that government's country).
3. **Multinational outlets & regional editions:** Assigned to the headquarters of the parent editorial entity unless the regional edition operates as an independent legal entity with local editorial control.
4. **Exile/diaspora media:** Assigned to the country of editorial focus or primary operation—documented inline in a notes column if ambiguous.

Some outlets have no country yet: they cover the world or a region, and were listed that way before these rules were written. Their `country` is empty and `scope` says what they cover.

Kosovo is written `XK`, a code that ISO 3166-1 leaves to users.

## 2. Bilateral Tension Scores (`data/country_tensions.tsv`)

Tension scores represent an editorial heuristic of geopolitical friction between two countries on a given topic. They are **not** empirical measurements and are intentionally kept in a separate file so consumers can opt out of them.

Each pair has four scores from 0 (no tension) to 3 (open conflict or rivalry): geopolitics, economy, society and culture. `EU` stands for the European Union as a whole, which ISO reserves but does not list as a country.
