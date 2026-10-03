---
sessionId: session-261003-120919-l4ha
---

# Requirements

### Overview & Goals
Dodać serwerowo renderowany panel GUI oparty o HTML i HTMX, dostępny obok istniejącego JSON REST API. Panel ma obsługiwać cały obecny zakres domeny: logowanie, pracowników wraz z wynagrodzeniami i kontaktami oraz użytkowników.

### Scope
- **W zakresie:** widok logowania i wylogowania, layout nawigacyjny, listy/szczegóły/formularze CRUD dla pracowników i użytkowników, edycja zagnieżdżonych wynagrodzeń i kontaktów, odpowiedzi pełnostronicowe oraz fragmenty HTMX, Bootstrap ładowany z CDN.
- **Poza zakresem:** przebudowa DAO, zmiana istniejącego kontraktu JSON REST, SPA/WASM, własny system CSS, migracje bazy danych.

### Functional Requirements
- Niezalogowany użytkownik trafia do widoku logowania; błędne dane pokazują komunikat w formularzu.
- Zalogowany użytkownik widzi panel i może przeglądać pracowników oraz ich dane powiązane.
- Operacje administracyjne są dostępne tylko zgodnie z obecnymi regułami `LoggedAsAdmin`.
- Formularze tworzenia i edycji zwracają fragment tabeli/szczegółu oraz komunikat sukcesu lub błędu bez pełnego przeładowania.
- Panel użytkowników umożliwia listowanie, tworzenie, edycję i usuwanie zgodnie z istniejącym API.
- Linki i formularze pozostają użyteczne także przy klasycznej nawigacji HTML, a odpowiedzi HTMX są fragmentami przeznaczonymi do podmiany wskazanych elementów.

# Technical Design

### Current Implementation
- `rest/src/lib.rs` rejestruje moduły `user`, `employee` i `session` przez `config_all`; `/` zwraca obecnie `Hello world`.
- `rest/src/employee.rs` i `rest/src/user.rs` mają handler-y JSON, endpointy `/template` oraz ochronę `Logged`/`LoggedAsAdmin` z `rest/src/session.rs`.
- `session.rs` utrzymuje cookie `session` w mapie `SESSIONS`; logowanie przyjmuje JSON, więc GUI potrzebuje osobnego handlera formularza lub wspólnego mechanizmu logowania.
- `dao/src/employees_dao.rs` udostępnia `EmployeeDTO` z `SalaryDTO` i `ContactDTO`, a `dao/src/lib.rs` eksportuje `Crud` i `Searchable`.

### Key Decisions
- GUI zostanie dodane jako moduł w crate `rest`, zgodnie z wybranym wariantem; `config_all` zarejestruje osobny zakres tras GUI bez mieszania odpowiedzi HTML z JSON.
- Widoki będą renderowane po stronie serwera z szablonów kompilowanych (np. `askama`), aby zachować typowanie kontekstu i uniknąć budowania osobnego frontendu.
- HTMX będzie używane do wymiany fragmentów tabel, formularzy i komunikatów; Bootstrap zostanie dołączony w layoutach przez CDN.
- Handler-y GUI będą wywoływać istniejące DAO/DTO i guardy, bez kopiowania logiki domenowej do warstwy prezentacji.
- Obecne endpointy REST będą rozpoznawać czy wywołanie było przez HTMX czy nie. Jeśli przez HTMX to zwrócą fragment HTML a jeśli nie to JSON.

### Proposed Changes
- Dodać `rest/src/gui.rs` z rejestracją tras oraz `rest/src/gui_handlers.rs` (lub podmodułami `auth`, `employees`, `users`) dla odpowiedzi pełnych i fragmentowych.
- Dodać kontekst widoków i szablony w `rest/templates/`: layout, logowanie, lista/szczegóły pracownika, formularze wynagrodzenia/kontaktu, lista/formularz użytkownika oraz komponenty komunikatów.
- Dodać obsługę `application/x-www-form-urlencoded` dla formularzy HTML, mapowanie błędów DAO na komunikaty i przekierowanie po udanym logowaniu/wylogowaniu.
- Dodać atrybuty `hx-get`, `hx-post`, `hx-put`/`hx-delete`, `hx-target`, `hx-swap` i `hx-push-url` tylko w miejscach wymagających częściowej aktualizacji.
- Zachować istniejące `/auth`, `/users` i `/employees` jako API; nowe trasy, np. `/ui/login`, `/ui/employees`, `/ui/employees/{id}` i `/ui/users`, będą zwracały HTML.
- Wykorzystać `Logged` i `LoggedAsAdmin` dla tras GUI, przy czym żądania przeglądarkowe otrzymają redirect do `/ui/login`, a żądania HTMX odpowiedni fragment/komunikat.

### File Structure
- **Modyfikowane:** `rest/Cargo.toml`, `rest/src/lib.rs`, `rest/src/session.rs` (wspólny mechanizm logowania/wylogowania i zachowanie dla GUI), ewentualnie `rest/src/user.rs` i `rest/src/employee.rs` tylko w celu wydzielenia współdzielonych operacji.
- **Dodawane:** `rest/src/gui.rs`, moduły handlerów GUI, `rest/templates/*.html` oraz testy tras GUI w istniejącym stylu testów integracyjnych.
- **Niemodyfikowane:** `dao/src/*`, migracje i kontrakty JSON, o ile implementacja nie ujawni brakującej operacji domenowej.

### Risks
- Obecna sesja jest pamięciowa i lokalna dla procesu; GUI zachowa tę samą właściwość i nie będzie wprowadzać trwałych sesji.
- Operacje pracowników są agregowane przez `EmployeeDTO`, więc formularz musi serializować cały wymagany agregat albo jawnie aktualizować jego części zgodnie z obecnym `Crud`.
- Dane haseł nie powinny być renderowane w tabelach ani logowane w widokach; formularz użytkownika powinien traktować hasło jako pole opcjonalne przy edycji.

# Testing

### Validation Approach
- Dodać testy handlerów z `actix_web::test`, sprawdzające status, `Content-Type`, redirecty, obecność kluczowych elementów HTML i fragmentów HTMX.
- Uruchomić istniejący zestaw testów workspace, aby potwierdzić brak regresji w API, sesji i DAO.

### Key Scenarios
- GET `/ui/login` renderuje formularz, poprawne logowanie ustawia cookie i przekierowuje do panelu, a błędne logowanie zwraca komunikat.
- GET `/ui/employees` bez sesji jest odrzucany lub przekierowywany, a z sesją renderuje listę; żądanie HTMX zwraca tylko fragment listy.
- Administrator może tworzyć/edytować/usuwać użytkowników i pracowników, zwykły użytkownik nie może wykonać operacji administracyjnych.
- Edycja pracownika renderuje i zapisuje wynagrodzenia oraz kontakty, a odpowiedź aktualizuje właściwy target HTMX.
- Wylogowanie usuwa sesję i uniemożliwia dalszy dostęp do chronionych stron.

### Edge Cases
- Błędny identyfikator, brak rekordu i błędy walidacji pokazują bezpieczny komunikat HTML zamiast panic lub JSON w widoku.
- Bezpośrednie wejście na fragment oraz zwykłe żądanie bez nagłówka HTMX mają przewidywalną odpowiedź.
- Hasła nie pojawiają się w renderowanym HTML ani w komunikatach błędów.

# Delivery Steps

### ✓ Step 1: Add server-rendered GUI foundation
Crate `rest` rejestruje podstawowy zakres `/ui` i renderuje wspólny layout oraz ekran logowania.
- Dodać zależność silnika szablonów i typy kontekstu widoków w `rest/Cargo.toml` oraz module GUI.
- Utworzyć layout z Bootstrap CDN, nawigacją i miejscem na komunikaty.
- Dodać trasę logowania, obsługę formularza i zachowanie redirect/fragment dla błędów.
- Zintegrować GUI z cookie `session` oraz istniejącą logiką `session.rs` bez zmiany tras JSON.

### ✓ Step 2: Implement employee panel and HTMX fragments
Panel pracowników obsługuje listę, szczegóły oraz formularze pracownika z wynagrodzeniami i kontaktami.
- Dodać handler-y HTML korzystające z `EmployeeDTO`, `Crud` i `Searchable` w `dao`.
- Utworzyć szablony listy, szczegółu i formularzy dla agregatu pracownika.
- Podłączyć akcje HTMX do odświeżania tabel, sekcji szczegółów i komunikatów.
- Zastosować `Logged` dla odczytu i `LoggedAsAdmin` dla operacji administracyjnych.

### ✓ Step 3: Implement user administration and session navigation
Panel użytkowników umożliwia administracyjne CRUD-y oraz pełny przepływ wylogowania.
- Dodać widoki listy i formularzy użytkowników z ochroną administracyjną.
- Mapować formularze HTML na istniejące operacje `dao::get_user`, `create_user`, `update_user` i `delete_user`.
- Ukryć hasła w tabelach i obsłużyć opcjonalną zmianę hasła podczas edycji.
- Dodać nawigację, wylogowanie oraz odpowiedzi HTMX dla sukcesów i błędów.

### ✓ Step 4: Validate HTMX GUI integration
Nowy panel przechodzi testy przepływów HTML/HTMX bez regresji istniejącego REST API.
- Dodać testy tras logowania, autoryzacji, list, CRUD-ów i fragmentów HTMX w testach crate `rest`/workspace.
- Sprawdzić statusy, cookie, redirecty, typy treści, selektory `hx-*` i brak ujawnienia haseł.
- Uruchomić pełne testy workspace oraz skorygować integrację z istniejącymi guardami i DTO.