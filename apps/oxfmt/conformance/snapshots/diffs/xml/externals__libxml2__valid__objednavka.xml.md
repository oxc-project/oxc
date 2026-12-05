# externals/libxml2/valid/objednavka.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,40 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8" ?>
+<!DOCTYPE objednavka SYSTEM "dtds/objednavka.dtd">
+<objednavka>
+    <AdDoručeni>
+        <Jméno>Jan Novák</Jméno>
+        <Ulice>Bělehradská 147</Ulice>
+        <Město>Praha 2</Město>
+        <PSČ>12000</PSČ>
+    </AdDoručeni>
+    <AdÚčtovací>
+        <Jméno>Petra Nováková</Jméno>
+        <Ulice>Anglická 15</Ulice>
+        <Město>Praha 2</Město>
+        <PSČ>12000</PSČ>
+    </AdÚčtovací>
+    <ZpůsobDopravy>DPD</ZpůsobDopravy>
+    <ZpůsobPlatby>dobírka</ZpůsobPlatby>
+    <DatumPřijetí>2004-11-14</DatumPřijetí>
+    <DatumDoručení>2004-11-19</DatumDoručení>
+    <ObsahObjednávky>
+        <Zboží>
+            <Kód>2N7-516</Kód>
+            <Název>Sekačka na trávu</Název>
+            <Počet jednotka="ks">1</Počet>
+            <Cena>2999</Cena>
+            <Popis>http://example.org/sekacka.html</Popis>
+        </Zboží>
+        <Zboží>
+            <Kód>Q3Y-116</Kód>
+            <Název>Travní semeno</Název>
+            <Počet jednotka="kg">2.5</Počet>
+            <Cena>127.50</Cena>
+        </Zboží>
+    </ObsahObjednávky>
+    <Komentář>
+        <Řádka
+    >O dodávku mám zájem pouze v případě, že se jedná o trávu v odrůdě konopí.</Řádka>
+        <Řádka>Dále jsem se chtěl zeptat, zda je doprava zdarma.</Řádka>
+    </Komentář>
+</objednavka>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!DOCTYPE objednavka SYSTEM "dtds/objednavka.dtd">
<objednavka>
    <AdDoručeni>
        <Jméno>Jan Novák</Jméno>
        <Ulice>Bělehradská 147</Ulice>
        <Město>Praha 2</Město>
        <PSČ>12000</PSČ>
    </AdDoručeni>
    <AdÚčtovací>
        <Jméno>Petra Nováková</Jméno>
        <Ulice>Anglická 15</Ulice>
        <Město>Praha 2</Město>
        <PSČ>12000</PSČ>
    </AdÚčtovací>
    <ZpůsobDopravy>DPD</ZpůsobDopravy>
    <ZpůsobPlatby>dobírka</ZpůsobPlatby>
    <DatumPřijetí>2004-11-14</DatumPřijetí>
    <DatumDoručení>2004-11-19</DatumDoručení>
    <ObsahObjednávky>
        <Zboží>
            <Kód>2N7-516</Kód>
            <Název>Sekačka na trávu</Název>
            <Počet jednotka="ks">1</Počet>
            <Cena>2999</Cena>
            <Popis>http://example.org/sekacka.html</Popis>
        </Zboží>
        <Zboží>
            <Kód>Q3Y-116</Kód>
            <Název>Travní semeno</Název>
            <Počet jednotka="kg">2.5</Počet>
            <Cena>127.50</Cena>
        </Zboží>
    </ObsahObjednávky>
    <Komentář>
        <Řádka
    >O dodávku mám zájem pouze v případě, že se jedná o trávu v odrůdě konopí.</Řádka>
        <Řádka>Dále jsem se chtěl zeptat, zda je doprava zdarma.</Řádka>
    </Komentář>
</objednavka>

`````

### Expected (prettier)

`````xml
ERROR
`````

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,39 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8"?>
+<!DOCTYPE objednavka SYSTEM "dtds/objednavka.dtd">
+<objednavka>
+  <AdDoručeni>
+    <Jméno>Jan Novák</Jméno>
+    <Ulice>Bělehradská 147</Ulice>
+    <Město>Praha 2</Město>
+    <PSČ>12000</PSČ>
+  </AdDoručeni>
+  <AdÚčtovací>
+    <Jméno>Petra Nováková</Jméno>
+    <Ulice>Anglická 15</Ulice>
+    <Město>Praha 2</Město>
+    <PSČ>12000</PSČ>
+  </AdÚčtovací>
+  <ZpůsobDopravy>DPD</ZpůsobDopravy>
+  <ZpůsobPlatby>dobírka</ZpůsobPlatby>
+  <DatumPřijetí>2004-11-14</DatumPřijetí>
+  <DatumDoručení>2004-11-19</DatumDoručení>
+  <ObsahObjednávky>
+    <Zboží>
+      <Kód>2N7-516</Kód>
+      <Název>Sekačka na trávu</Název>
+      <Počet jednotka="ks">1</Počet>
+      <Cena>2999</Cena>
+      <Popis>http://example.org/sekacka.html</Popis>
+    </Zboží>
+    <Zboží>
+      <Kód>Q3Y-116</Kód>
+      <Název>Travní semeno</Název>
+      <Počet jednotka="kg">2.5</Počet>
+      <Cena>127.50</Cena>
+    </Zboží>
+  </ObsahObjednávky>
+  <Komentář>
+    <Řádka>O dodávku mám zájem pouze v případě, že se jedná o trávu v odrůdě konopí.</Řádka>
+    <Řádka>Dále jsem se chtěl zeptat, zda je doprava zdarma.</Řádka>
+  </Komentář>
+</objednavka>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE objednavka SYSTEM "dtds/objednavka.dtd">
<objednavka>
  <AdDoručeni>
    <Jméno>Jan Novák</Jméno>
    <Ulice>Bělehradská 147</Ulice>
    <Město>Praha 2</Město>
    <PSČ>12000</PSČ>
  </AdDoručeni>
  <AdÚčtovací>
    <Jméno>Petra Nováková</Jméno>
    <Ulice>Anglická 15</Ulice>
    <Město>Praha 2</Město>
    <PSČ>12000</PSČ>
  </AdÚčtovací>
  <ZpůsobDopravy>DPD</ZpůsobDopravy>
  <ZpůsobPlatby>dobírka</ZpůsobPlatby>
  <DatumPřijetí>2004-11-14</DatumPřijetí>
  <DatumDoručení>2004-11-19</DatumDoručení>
  <ObsahObjednávky>
    <Zboží>
      <Kód>2N7-516</Kód>
      <Název>Sekačka na trávu</Název>
      <Počet jednotka="ks">1</Počet>
      <Cena>2999</Cena>
      <Popis>http://example.org/sekacka.html</Popis>
    </Zboží>
    <Zboží>
      <Kód>Q3Y-116</Kód>
      <Název>Travní semeno</Název>
      <Počet jednotka="kg">2.5</Počet>
      <Cena>127.50</Cena>
    </Zboží>
  </ObsahObjednávky>
  <Komentář>
    <Řádka>O dodávku mám zájem pouze v případě, že se jedná o trávu v odrůdě konopí.</Řádka>
    <Řádka>Dále jsem se chtěl zeptat, zda je doprava zdarma.</Řádka>
  </Komentář>
</objednavka>

`````

### Expected (prettier)

`````xml
ERROR
`````

## Option 3

`````json
{"printWidth":120,"xmlWhitespaceSensitivity":"preserve","xmlQuoteAttributes":"single"}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,39 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='UTF-8' ?>
+<!DOCTYPE objednavka SYSTEM "dtds/objednavka.dtd">
+<objednavka>
+  <AdDoručeni>
+    <Jméno>Jan Novák</Jméno>
+    <Ulice>Bělehradská 147</Ulice>
+    <Město>Praha 2</Město>
+    <PSČ>12000</PSČ>
+  </AdDoručeni>
+  <AdÚčtovací>
+    <Jméno>Petra Nováková</Jméno>
+    <Ulice>Anglická 15</Ulice>
+    <Město>Praha 2</Město>
+    <PSČ>12000</PSČ>
+  </AdÚčtovací>
+  <ZpůsobDopravy>DPD</ZpůsobDopravy>
+  <ZpůsobPlatby>dobírka</ZpůsobPlatby>
+  <DatumPřijetí>2004-11-14</DatumPřijetí>
+  <DatumDoručení>2004-11-19</DatumDoručení>
+  <ObsahObjednávky>
+    <Zboží>
+      <Kód>2N7-516</Kód>
+      <Název>Sekačka na trávu</Název>
+      <Počet jednotka='ks'>1</Počet>
+      <Cena>2999</Cena>
+      <Popis>http://example.org/sekacka.html</Popis>
+    </Zboží>
+    <Zboží>
+      <Kód>Q3Y-116</Kód>
+      <Název>Travní semeno</Název>
+      <Počet jednotka='kg'>2.5</Počet>
+      <Cena>127.50</Cena>
+    </Zboží>
+  </ObsahObjednávky>
+  <Komentář>
+    <Řádka>O dodávku mám zájem pouze v případě, že se jedná o trávu v odrůdě konopí.</Řádka>
+    <Řádka>Dále jsem se chtěl zeptat, zda je doprava zdarma.</Řádka>
+  </Komentář>
+</objednavka>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!DOCTYPE objednavka SYSTEM "dtds/objednavka.dtd">
<objednavka>
  <AdDoručeni>
    <Jméno>Jan Novák</Jméno>
    <Ulice>Bělehradská 147</Ulice>
    <Město>Praha 2</Město>
    <PSČ>12000</PSČ>
  </AdDoručeni>
  <AdÚčtovací>
    <Jméno>Petra Nováková</Jméno>
    <Ulice>Anglická 15</Ulice>
    <Město>Praha 2</Město>
    <PSČ>12000</PSČ>
  </AdÚčtovací>
  <ZpůsobDopravy>DPD</ZpůsobDopravy>
  <ZpůsobPlatby>dobírka</ZpůsobPlatby>
  <DatumPřijetí>2004-11-14</DatumPřijetí>
  <DatumDoručení>2004-11-19</DatumDoručení>
  <ObsahObjednávky>
    <Zboží>
      <Kód>2N7-516</Kód>
      <Název>Sekačka na trávu</Název>
      <Počet jednotka='ks'>1</Počet>
      <Cena>2999</Cena>
      <Popis>http://example.org/sekacka.html</Popis>
    </Zboží>
    <Zboží>
      <Kód>Q3Y-116</Kód>
      <Název>Travní semeno</Název>
      <Počet jednotka='kg'>2.5</Počet>
      <Cena>127.50</Cena>
    </Zboží>
  </ObsahObjednávky>
  <Komentář>
    <Řádka>O dodávku mám zájem pouze v případě, že se jedná o trávu v odrůdě konopí.</Řádka>
    <Řádka>Dále jsem se chtěl zeptat, zda je doprava zdarma.</Řádka>
  </Komentář>
</objednavka>

`````

### Expected (prettier)

`````xml
ERROR
`````
