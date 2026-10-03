---
sessionId: session-261003-114504-9c2e
---

# Requirements

### Cel
Dokończyć niepełną implementację backendu zgodnie z `README.md`, tak aby obsługa pracowników, kontaktów i wynagrodzeń działała bez panik oraz była objęta testami.

### Zakres
- Zaimplementować `/employees/template` oraz pełną obsługę CRUD pracownika.
- Zastąpić `todo!()` w `dao/src/contacts_dao.rs` i `dao/src/salaries_dao.rs` działającymi operacjami DAO.
- Zapewnić atomowy zapis `EmployeeDTO`, propagowanie błędów i rollback transakcji.
- Dodać walidację identyfikatorów i kontrolowane odpowiedzi `400`/`404` zamiast `unwrap()`.
- Uzupełnić testy CRUD, wyszukiwania, walidacji i rollbacku.
- Zweryfikować zgodność `Dockerfile` z nazwą binarium z `Cargo.toml`.

### Poza zakresem
- Zmiana frameworka lub schematu API.
- Migracje niezwiązane z istniejącym modelem pracownika, kontaktu i wynagrodzenia.
- Pełna przebudowa mechanizmu uwierzytelniania; kwestie haseł i ciasteczek należy potraktować jako osobny etap hardeningu, jeśli nie są konieczne do przejścia testów.

# Technical Design

### Obecna implementacja
- `rest/src/employee.rs` udostępnia endpointy pracowników, ale `/employees/template` zwraca `NOT YET IMPLEMENTED`.
- `dao/src/contacts_dao.rs` i `dao/src/salaries_dao.rs` zawierają `todo!()` w ścieżkach pobierania/wyszukiwania danych.
- `dao/src/employees_dao.rs` zapisuje powiązane dane `EmployeeDTO`, lecz używa `unwrap()` i ignoruje błąd usuwania powiązań.
- `rest/src/user.rs` i `rest/src/employee.rs` parsują identyfikatory przez `unwrap()`, a dostęp do użytkownika również może panikować.
- Testy w `src/main_tests.rs` i `src/employee_tests.rs` nie pokrywają kompletnego przepływu pracownika.

### Proponowane zmiany
- Zachować istniejący podział `rest` → `dao` → Diesel/SQLite oraz wzorce odpowiedzi używane przez `rest/src/user.rs`.
- W `contacts_dao.rs` i `salaries_dao.rs` użyć istniejących modeli, tabel i `QueryResult`, implementując pobieranie, wyszukiwanie, zapis oraz usuwanie zgodnie z analogicznymi metodami pracowników.
- W `employees_dao.rs` wykonać wszystkie operacje `EmployeeDTO` w jednej transakcji i propagować każdy błąd przez `?`; nie używać `unwrap()` ani ignorowania wyników.
- W handlerach REST mapować niepoprawny identyfikator na `400`, brak rekordu na `404`, a błędy DAO na istniejący format błędu serwera.
- Uzupełnić `/employees/template` danymi zgodnymi z kontraktem DTO i istniejącymi migracjami `create_employee`, `create_salary`, `create_contact`.
- Sprawdzić konfigurację obrazu w `Dockerfile` względem binarium deklarowanego w głównym `Cargo.toml`.

### Kontrakty i pliki
- Zmodyfikowane: `rest/src/employee.rs`, `rest/src/user.rs`, `dao/src/employees_dao.rs`, `dao/src/contacts_dao.rs`, `dao/src/salaries_dao.rs`, `Dockerfile`.
- Testy: `src/employee_tests.rs`, `src/main_tests.rs` oraz ewentualnie testy modułowe DAO przy istniejącym układzie projektu.
- Dane i relacje pozostają zgodne z `dao/src/models.rs` oraz migracjami w `migrations/`.

# Testing

### Walidacja
- Uruchomić kompilację i istniejący zestaw testów projektu.
- Zweryfikować tworzenie, odczyt, aktualizację i usuwanie pracownika wraz z kontaktami i wynagrodzeniami.
- Sprawdzić wyszukiwanie kontaktów i wynagrodzeń oraz działanie `/employees/template`.

### Przypadki błędów
- Niepoprawny identyfikator zwraca `400`, a nie powoduje panic.
- Brak pracownika lub użytkownika zwraca `404`.
- Błąd zapisu elementu powiązanego nie pozostawia częściowo zapisanych danych pracownika.
- Usuwanie nieistniejących powiązań i błędy DAO są jawnie obsłużone.

### Regresje
- Logowanie, autoryzacja i istniejące endpointy użytkowników nadal działają.
- Dockerfile wskazuje istniejące binarium i obraz uruchamia aplikację.

# Delivery Steps

### ✓ Step 1: Dokończ DAO kontaktów i wynagrodzeń
Warstwa DAO obsługuje pełny odczyt, wyszukiwanie, zapis i usuwanie kontaktów oraz wynagrodzeń bez `todo!()`.

- Zaimplementować brakujące ścieżki w `dao/src/contacts_dao.rs`.
- Zaimplementować brakujące ścieżki w `dao/src/salaries_dao.rs`.
- Oprzeć zapytania na modelach z `dao/src/models.rs`, tabelach Diesel i istniejących typach `QueryResult`.
- Dodać walidację podstawowych przypadków braku danych na poziomie wywołujących warstw.

### ✓ Step 2: Uodpornij zapis EmployeeDTO
Zapis i aktualizacja `EmployeeDTO` są atomowe, a każdy błąd operacji powiązanej jest propagowany.

- Zmienić logikę w `dao/src/employees_dao.rs`, aby operacje pracownika, pensji i kontaktów wykonywały się w jednej transakcji.
- Usunąć `unwrap()` z zapisu powiązanych rekordów.
- Propagować błędy usuwania i zapisu zamiast je ignorować.
- Zachować istniejące relacje oraz kolejność operacji wymaganą przez klucze obce.

### ✓ Step 3: Uzupełnij endpointy pracowników i walidację
API pracowników udostępnia template i zwraca kontrolowane odpowiedzi dla niepoprawnych lub nieistniejących identyfikatorów.

- Zaimplementować `/employees/template` w `rest/src/employee.rs`.
- Uzupełnić obsługę CRUD, korzystając z zakończonych metod DAO.
- Zastąpić `path.parse().unwrap()` walidacją mapowaną na `400`.
- Analogicznie zabezpieczyć pobieranie użytkownika w `rest/src/user.rs` przed panic i mapować brak rekordu na `404`.
- Zweryfikować `Dockerfile` względem nazwy binarium z `Cargo.toml`.

### ✓ Step 4: Dodaj testy przepływu i regresji
Testy potwierdzają kompletną obsługę pracownika oraz odporność API na błędy.

- Rozszerzyć `src/employee_tests.rs` o CRUD pracownika z kontaktami i wynagrodzeniami.
- Dodać testy wyszukiwania oraz `/employees/template`.
- Dodać test rollbacku, gdy zapis elementu powiązanego kończy się błędem.
- Dodać przypadki niepoprawnych identyfikatorów i brakujących rekordów.
- Uruchomić testy istniejące w `src/main_tests.rs` i sprawdzić brak regresji logowania oraz autoryzacji.