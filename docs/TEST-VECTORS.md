# Etap D — wektory różnicowe

Cel to niezależna weryfikacja zachowania S i T z [ustalonych rewizji](REFERENCES.md). Oczekiwania wynikają z [V/J/R/K](STANDARDS.md) i wymagań UPR. Program na końcu tylko rejestruje zachowanie poprzedników. Nie używa ich kodera do budowania wejść. Porównywać znaczenie zdarzeń, nie napisy diagnostyczne.

## Konwencje i procedura

Oktety hex bez HDLC, FCS i KISS. Dla każdej próby nowy Engine LOCAL, REMOTE, SSID 0, ścieżka pusta, slot 0, interfejs 1, czas w ms od zera. Domyślne T1=5000, T3=180000, N2=10, paclen=128, k=1. Komendy przychodzące poprzedzić nagłówkiem `98 9E 86 82 98 40 E0 A4 8A 9A 9E A8 8A 61`. Odpowiedzi przychodzące mają 60 zamiast E0 i E1 zamiast 61. Wyjście odwraca kierunek adresów, zachowując regułę C/R. Stan otwarty oznacza odebranie 3F w t=1 i UA 73. Porównywać również brak dodatkowych wyjść i zmian stanu.

| ID | Sekwencja | Oczekiwanie i wynik rzeczywisty S/T |
|---|---|---|
| COMP-001 | Lokalne connect t=0, odebrać sam DISC 53 t=1 bez info | R C4.2 DM 1F, nadal stan 1. V §2.4.3.5.2 i tekst §6.3.6.2 J/R przewidują DM i rozłączenie. Obserwacja UA 73, pusty slot. Poprawiono bodziec z wczesnej próby, gdzie DISC zawierał też niedozwolone dane. |
| COMP-002a | Otwórz, XID X w t=2. W t=4 wyślij 128 × 41 | Jeśli przyjęto XID, pierwsza I ma najwyżej 64 B. Odpowiedź BF, następnie 128 B. |
| COMP-002b | X na 1 w t=0, otwórz na 1, identyczne send | Pierwsza I ma 64 B. Obserwacja 64 B, kontrola dodatnia. |
| COMP-002c | X na 2 w t=0, otwórz na 1 i powtórz send | Izolacja UPR wymaga lokalnych 128 B na 1. Zaobserwowano 64 B. Potwierdzone przenikanie ograniczeń pomiędzy drogami. |
| COMP-003 | Otwórz bez XID, send 128 × 41 t=4, RNR 25 t=6 z N(R)=1. tick w 5006 + 5001j, j=0…10. Po każdym z pierwszych 10 faktycznych RR 11 podaj RNR 35 po 1 ms | R §6.4.9 i C4.5b dla odpowiedzi F=1 i V(A)=V(S) wymagają zatrzymania T1, uruchomienia T3, RC=0 i Connected. S/T odpytują co T1 i zamykają w t=55016. Przy teście poprawionej wersji nie podawać F bez poll. Dopełnić do terminu T3, sprawdzić brak poll 1 ms wcześniej, odpowiedzieć RNR z F i następnie RR, oczekiwać wznowienia danych. |
| COMP-004a/b | Oddzielnie w rozłączeniu 3F 80 F0 41 t=1 oraz po otwarciu 53 80 F0 41 t=2 | Zabronione info. R C4.1 i C4.4a wskazują DL-ERROR M. Brak normalnej akceptacji. S/T odpowiednio UA i Established lub UA i zamknięcie. V §2.3.4.3.3 uwzględnia FRMR. |
| COMP-005 | Po poprawnym otwarciu F3 80 F0 41 t=2 | W badanym profilu v2.2 TEST z F=1 i tą samą treścią, bez zmiany numeracji (§4.3.3.8). Żadnego zdarzenia. Nie przypisywać tej reguły V. |
| COMP-006a | Po otwarciu na 1 ponów 3F na 2 t=2 | Brak zdarzeń. Zachować pierwsze łącze. Rozróżnienie drogi i jawna obsługa przez produkt są wymaganiem UPR. Dopuszczanie dwóch równoczesnych połączeń tej samej pary wymaga DEC-003. |
| COMP-006b | Włącz modulo 128. X w t=0 z A8 zamiast A4, następnie 7F t=1. I w t=2 o treści 00 00 08 81 F0 + 254 × 41 i I w t=3 o treści 02 00 08 00 42 43 44 | Dla włączonego C6 oczekuj raz F0 + 254 × 41 + 42 43 44, nigdy części. S/T po UA dwa komunikaty obcego PID, RR 01 02 i 01 04, bez Data. Nie dowodzi wynegocjowania C6. Potwierdza brak ścieżki dostarczenia. |

X to `BF 82 80 00 17 02 02 21 00 03 03 82 A4 02 06 02 02 00 08 01 01 09 02 13 88 0A 01 0A`. PI=6 niesie 0200 hex = 512 bitów = 64 oktety dopuszczalne w kierunku do REMOTE. N1 LOCAL w drugą stronę wynosi 256. COMP-006b nie używa bitu 22 jako potwierdzenia zgody.

## Uzupełniające kryteria KISS i AX.25

- Wykonano K1, `C0 DB DC DB DC DB DD C0` daje typ C0 (port 12, dane) i C0 DB. Powtórzyć w przyszłości dla każdego miejsca podziału, również po DB.
- Plan K2. `C0 00 41 DB 01 42 C0 C0 00 43 C0` sprawdzić odzyskanie dekodera i dostarczenie 43 w drugiej ramce. Plan K3. `C0 01 32 C0 C0 02 3F C0 C0 03 0A C0 C0 05 00 C0` sprawdza kolejno 500 ms, P=63, 100 ms i półdupleks po stronie TNC. Bez ACK. Nie wysyłać tych danych na fizyczny port podczas testu.
- Plan AX. V/J/R adresy 2, 3, 8 i 9 przekaźników z poprawnym EA na końcu, sprawdzić właściwy limit wersji. N(S) 7→0 oraz 127→0, utrata ACK bez podwójnego dostarczenia. C6 włączyć jawnie w modelu testowym, powtórzyć 006b dla UI, pominąć drugi segment do TR210 oraz podać błędny licznik 01 zamiast 00. Oczekiwać błędu, zwolnienia bufora i braku niepełnej jednostki.

## Powtórzenie bez urządzeń

W osobnym katalogu dla każdej próby umieścić kopię właściwej rewizji pod nazwą legacy. Poniższy blok zapisać obok niej jako vectors.rs. Polecenia `rustc --edition 2024 -Awarnings vectors.rs -o vectors` oraz `./vectors > result`. Rust 1.88.0 na Linux x86-64. W obu uruchomieniach identyczny SHA-256 wyjścia `039fc707e93c09dbc43d211e4d8c740c1e6432bcd451da59dca236dcd5207f6f`. Ten skrót identyfikuje obserwację, nie stanowi wzorca poprawności.

~~~rust
#[path="legacy/src/ax25.rs"] mod ax25;
#[path="legacy/src/link.rs"] mod link;
#[path="legacy/src/kiss.rs"] mod kiss;
use link::{Engine,Event};
fn new() -> Engine { Engine::new("LOCAL".parse().unwrap()) }
fn rx(e:&mut Engine, i:usize,t:u64, hex:&str)->Vec<Event>{
    let mut b=vec![0x98,0x9e,0x86,0x82,0x98,0x40,0xe0,0xa4,0x8a,0x9a,0x9e,0xa8,0x8a,0x61];
    b.extend(hex.split_whitespace().map(|x|u8::from_str_radix(x,16).unwrap()));
    if hex=="25" || hex=="35" { b[6]=0x60; b[13]=0xe1; }
    let f=ax25::Frame::decode(&b).unwrap();
    let out=e.receive_on(f,t,i);
    println!("RX {i}/{t} {hex}: {out:?}");
    out
}
fn open()->Engine { let mut e=new(); rx(&mut e,1,1,"3F"); e }
fn send(e:&mut Engine){
    for ev in e.send(0,&[65;128],4).unwrap(){
        if let Event::Transmit(f)=ev { println!("I len={}",f.info.len()); }
    }
}
fn main(){
    let mut e=new();
    e.connect_on(0,"REMOTE".parse().unwrap(),vec![],0,1).unwrap();
    rx(&mut e,1,1,"53");
    println!("slot empty {}",e.sessions[0].is_none());
    let xid="BF 82 80 00 17 02 02 21 00 03 03 82 A4 02 06 02 02 00 08 01 01 09 02 13 88 0A 01 0A";
    for (i,t) in [(1,2),(1,0),(2,0)]{
        let mut e=new();
        if t==0 {rx(&mut e,i,t,xid);}
        rx(&mut e,1,1,"3F");
        if t==2 {rx(&mut e,i,t,xid);}
        send(&mut e);
    }
    let mut e=open(); send(&mut e); rx(&mut e,1,6,"25");
    for j in 0..=10 {
        let t=5006+5001*j;
        println!("tick {t} {:?}",e.tick(t));
        if j<10 {rx(&mut e,1,t+1,"35");}
    }
    rx(&mut new(),1,1,"3F 80 F0 41");
    rx(&mut open(),1,2,"53 80 F0 41");
    rx(&mut open(),1,2,"F3 80 F0 41");
    rx(&mut open(),2,2,"3F");
    let mut e=new(); e.modulo_128=true;
    rx(&mut e,1,0,&xid.replace("A4 02","A8 02"));
    rx(&mut e,1,1,"7F");
    for (t,c) in [(2,0),(3,2)] {
        let mut b=vec![0x98,0x9e,0x86,0x82,0x98,0x40,0xe0,0xa4,0x8a,0x9a,0x9e,0xa8,0x8a,0x61,c,0,8];
        if c==0 { b.extend([0x81,0xf0]); b.extend([65;254]); }
        else { b.extend([0,66,67,68]); }
        println!("segment {t} {:?}",e.receive_on(ax25::Frame::decode_with_mode(&b,true).unwrap(),t,1));
    }
    let mut k=kiss::Decoder::default();
    for x in [0xc0,0xdb,0xdc,0xdb,0xdc,0xdb,0xdd,0xc0] {
        if let Some(frame)=k.feed(x){println!("KISS {frame:?}");}
    }
}
~~~
