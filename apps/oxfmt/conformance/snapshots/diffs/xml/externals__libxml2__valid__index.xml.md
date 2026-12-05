# externals/libxml2/valid/index.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,115 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="iso-8859-1" ?>
+<!DOCTYPE NewsML SYSTEM "dtds/NewsMLv1.2.dtd" [
+  <!ENTITY % nitf SYSTEM "dtds/nitf-2-5.dtd">
+  %nitf;
+]>
+<NewsML>
+  <Catalog Href="http://www.afp.com/dtd/AFPCatalog.xml" />
+  <NewsEnvelope>
+    <DateAndTime>20011022T154508Z</DateAndTime>
+  </NewsEnvelope>
+  <NewsItem>
+    <Identification>
+      <NewsIdentifier>
+        <ProviderId>afp.com</ProviderId>
+        <DateId>20011022</DateId>
+        <NewsItemId>mmd--deutsch--journal--spo</NewsItemId>
+        <RevisionId PreviousRevision="0" Update="N">1</RevisionId>
+        <PublicIdentifier
+        >urn:NewsML:afp.com:20011022:mmd--deutsch--journal--spo:1</PublicIdentifier>
+      </NewsIdentifier>
+      <NameLabel>HINTERGRUND</NameLabel>
+    </Identification>
+    <NewsManagement>
+      <NewsItemType FormalName="News" />
+      <FirstCreated>20011022T154508Z</FirstCreated>
+      <ThisRevisionCreated>20011022T154508Z</ThisRevisionCreated>
+      <Status FormalName="Usable" />
+    </NewsManagement>
+    <NewsComponent>
+      <AdministrativeMetadata>
+        <Provider>
+          <Party FormalName="AFP" />
+        </Provider>
+      </AdministrativeMetadata>
+      <DescriptiveMetadata>
+        <Language FormalName="de" /> 
+      </DescriptiveMetadata>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Berliner SPD f�hrt Gespr�che mit FDP und Gr�nen</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022154450.sq80bp9h.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>INFOGRAFIK: Das Berliner Wahlergebnis</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022113032.remo00m7.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Schwierige Koalitionsverhandlungen in Berlin</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022124314.9hv2kozk.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine
+          >Die Lieblingsfarben des Kanzlers sind Rot Gelb Gr�n</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022134541.cmmaoim7.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>INFOGRAFIK: Wen w�hlt Wowereit?</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022122545.hl3z2as6.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine
+          >CDU ist auch in kommunalen Rath�usern der Verlierer</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022120205.b8sykfvu.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Gutes Abschneiden der PDS hat verschiedene Gr�nde</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022134159.agvne048.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Ans Regieren hat sich Klaus Wowereit gew�hnt</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021161031.1oq7qyub.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Steffel brachte CDU nicht auf Erfolgskurs</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021165007.kt9qog9m.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine
+          >Sibyll Klotz: Vollblutpolitikerin mit "Berliner Schnauze"</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021184658.lctevest.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Mit Gysi muss weiter gerechnet werden</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021180441.6tpvgx0y.xml" />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Rexrodt - das Stehaufm�nnchen der Berliner FDP</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021165558.gujrz59m.xml" />
+      </NewsComponent>
+    </NewsComponent>
+  </NewsItem>
+</NewsML>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="iso-8859-1" ?>
<!DOCTYPE NewsML SYSTEM "dtds/NewsMLv1.2.dtd" [
  <!ENTITY % nitf SYSTEM "dtds/nitf-2-5.dtd">
  %nitf;
]>
<NewsML>
  <Catalog Href="http://www.afp.com/dtd/AFPCatalog.xml" />
  <NewsEnvelope>
    <DateAndTime>20011022T154508Z</DateAndTime>
  </NewsEnvelope>
  <NewsItem>
    <Identification>
      <NewsIdentifier>
        <ProviderId>afp.com</ProviderId>
        <DateId>20011022</DateId>
        <NewsItemId>mmd--deutsch--journal--spo</NewsItemId>
        <RevisionId PreviousRevision="0" Update="N">1</RevisionId>
        <PublicIdentifier
        >urn:NewsML:afp.com:20011022:mmd--deutsch--journal--spo:1</PublicIdentifier>
      </NewsIdentifier>
      <NameLabel>HINTERGRUND</NameLabel>
    </Identification>
    <NewsManagement>
      <NewsItemType FormalName="News" />
      <FirstCreated>20011022T154508Z</FirstCreated>
      <ThisRevisionCreated>20011022T154508Z</ThisRevisionCreated>
      <Status FormalName="Usable" />
    </NewsManagement>
    <NewsComponent>
      <AdministrativeMetadata>
        <Provider>
          <Party FormalName="AFP" />
        </Provider>
      </AdministrativeMetadata>
      <DescriptiveMetadata>
        <Language FormalName="de" /> 
      </DescriptiveMetadata>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Berliner SPD f�hrt Gespr�che mit FDP und Gr�nen</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022154450.sq80bp9h.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>INFOGRAFIK: Das Berliner Wahlergebnis</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022113032.remo00m7.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Schwierige Koalitionsverhandlungen in Berlin</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022124314.9hv2kozk.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine
          >Die Lieblingsfarben des Kanzlers sind Rot Gelb Gr�n</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022134541.cmmaoim7.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>INFOGRAFIK: Wen w�hlt Wowereit?</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022122545.hl3z2as6.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine
          >CDU ist auch in kommunalen Rath�usern der Verlierer</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022120205.b8sykfvu.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Gutes Abschneiden der PDS hat verschiedene Gr�nde</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022134159.agvne048.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Ans Regieren hat sich Klaus Wowereit gew�hnt</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021161031.1oq7qyub.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Steffel brachte CDU nicht auf Erfolgskurs</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021165007.kt9qog9m.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine
          >Sibyll Klotz: Vollblutpolitikerin mit "Berliner Schnauze"</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021184658.lctevest.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Mit Gysi muss weiter gerechnet werden</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021180441.6tpvgx0y.xml" />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Rexrodt - das Stehaufm�nnchen der Berliner FDP</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021165558.gujrz59m.xml" />
      </NewsComponent>
    </NewsComponent>
  </NewsItem>
</NewsML>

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
@@ -1,1 +1,117 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="iso-8859-1"?>
+<!DOCTYPE NewsML SYSTEM "dtds/NewsMLv1.2.dtd" [
+  <!ENTITY % nitf SYSTEM "dtds/nitf-2-5.dtd">
+  %nitf;
+]>
+<NewsML>
+  <Catalog Href="http://www.afp.com/dtd/AFPCatalog.xml"/>
+  <NewsEnvelope>
+    <DateAndTime>20011022T154508Z</DateAndTime>
+  </NewsEnvelope>
+  <NewsItem>
+    <Identification>
+      <NewsIdentifier>
+        <ProviderId>afp.com</ProviderId>
+        <DateId>20011022</DateId>
+        <NewsItemId>mmd--deutsch--journal--spo</NewsItemId>
+        <RevisionId
+          PreviousRevision="0"
+          Update="N">
+          1
+        </RevisionId>
+        <PublicIdentifier>
+          urn:NewsML:afp.com:20011022:mmd--deutsch--journal--spo:1
+        </PublicIdentifier>
+      </NewsIdentifier>
+      <NameLabel>HINTERGRUND</NameLabel>
+    </Identification>
+    <NewsManagement>
+      <NewsItemType FormalName="News"/>
+      <FirstCreated>20011022T154508Z</FirstCreated>
+      <ThisRevisionCreated>20011022T154508Z</ThisRevisionCreated>
+      <Status FormalName="Usable"/>
+    </NewsManagement>
+    <NewsComponent>
+      <AdministrativeMetadata>
+        <Provider>
+          <Party FormalName="AFP"/>
+        </Provider>
+      </AdministrativeMetadata>
+      <DescriptiveMetadata>
+        <Language FormalName="de"/>
+      </DescriptiveMetadata>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Berliner SPD f�hrt Gespr�che mit FDP und Gr�nen</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022154450.sq80bp9h.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>INFOGRAFIK: Das Berliner Wahlergebnis</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022113032.remo00m7.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Schwierige Koalitionsverhandlungen in Berlin</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022124314.9hv2kozk.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Die Lieblingsfarben des Kanzlers sind Rot Gelb Gr�n</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022134541.cmmaoim7.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>INFOGRAFIK: Wen w�hlt Wowereit?</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022122545.hl3z2as6.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>CDU ist auch in kommunalen Rath�usern der Verlierer</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022120205.b8sykfvu.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Gutes Abschneiden der PDS hat verschiedene Gr�nde</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011022134159.agvne048.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Ans Regieren hat sich Klaus Wowereit gew�hnt</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021161031.1oq7qyub.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Steffel brachte CDU nicht auf Erfolgskurs</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021165007.kt9qog9m.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Sibyll Klotz: Vollblutpolitikerin mit "Berliner Schnauze"</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021184658.lctevest.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Mit Gysi muss weiter gerechnet werden</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021180441.6tpvgx0y.xml"/>
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Rexrodt - das Stehaufm�nnchen der Berliner FDP</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem="011021165558.gujrz59m.xml"/>
+      </NewsComponent>
+    </NewsComponent>
+  </NewsItem>
+</NewsML>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="iso-8859-1"?>
<!DOCTYPE NewsML SYSTEM "dtds/NewsMLv1.2.dtd" [
  <!ENTITY % nitf SYSTEM "dtds/nitf-2-5.dtd">
  %nitf;
]>
<NewsML>
  <Catalog Href="http://www.afp.com/dtd/AFPCatalog.xml"/>
  <NewsEnvelope>
    <DateAndTime>20011022T154508Z</DateAndTime>
  </NewsEnvelope>
  <NewsItem>
    <Identification>
      <NewsIdentifier>
        <ProviderId>afp.com</ProviderId>
        <DateId>20011022</DateId>
        <NewsItemId>mmd--deutsch--journal--spo</NewsItemId>
        <RevisionId
          PreviousRevision="0"
          Update="N">
          1
        </RevisionId>
        <PublicIdentifier>
          urn:NewsML:afp.com:20011022:mmd--deutsch--journal--spo:1
        </PublicIdentifier>
      </NewsIdentifier>
      <NameLabel>HINTERGRUND</NameLabel>
    </Identification>
    <NewsManagement>
      <NewsItemType FormalName="News"/>
      <FirstCreated>20011022T154508Z</FirstCreated>
      <ThisRevisionCreated>20011022T154508Z</ThisRevisionCreated>
      <Status FormalName="Usable"/>
    </NewsManagement>
    <NewsComponent>
      <AdministrativeMetadata>
        <Provider>
          <Party FormalName="AFP"/>
        </Provider>
      </AdministrativeMetadata>
      <DescriptiveMetadata>
        <Language FormalName="de"/>
      </DescriptiveMetadata>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Berliner SPD f�hrt Gespr�che mit FDP und Gr�nen</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022154450.sq80bp9h.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>INFOGRAFIK: Das Berliner Wahlergebnis</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022113032.remo00m7.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Schwierige Koalitionsverhandlungen in Berlin</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022124314.9hv2kozk.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Die Lieblingsfarben des Kanzlers sind Rot Gelb Gr�n</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022134541.cmmaoim7.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>INFOGRAFIK: Wen w�hlt Wowereit?</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022122545.hl3z2as6.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>CDU ist auch in kommunalen Rath�usern der Verlierer</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022120205.b8sykfvu.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Gutes Abschneiden der PDS hat verschiedene Gr�nde</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011022134159.agvne048.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Ans Regieren hat sich Klaus Wowereit gew�hnt</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021161031.1oq7qyub.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Steffel brachte CDU nicht auf Erfolgskurs</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021165007.kt9qog9m.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Sibyll Klotz: Vollblutpolitikerin mit "Berliner Schnauze"</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021184658.lctevest.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Mit Gysi muss weiter gerechnet werden</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021180441.6tpvgx0y.xml"/>
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Rexrodt - das Stehaufm�nnchen der Berliner FDP</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem="011021165558.gujrz59m.xml"/>
      </NewsComponent>
    </NewsComponent>
  </NewsItem>
</NewsML>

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
@@ -1,1 +1,111 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='iso-8859-1' ?>
+<!DOCTYPE NewsML SYSTEM "dtds/NewsMLv1.2.dtd" [
+  <!ENTITY % nitf SYSTEM "dtds/nitf-2-5.dtd">
+  %nitf;
+]>
+<NewsML>
+  <Catalog Href='http://www.afp.com/dtd/AFPCatalog.xml' />
+  <NewsEnvelope>
+    <DateAndTime>20011022T154508Z</DateAndTime>
+  </NewsEnvelope>
+  <NewsItem>
+    <Identification>
+      <NewsIdentifier>
+        <ProviderId>afp.com</ProviderId>
+        <DateId>20011022</DateId>
+        <NewsItemId>mmd--deutsch--journal--spo</NewsItemId>
+        <RevisionId PreviousRevision='0' Update='N'>1</RevisionId>
+        <PublicIdentifier>urn:NewsML:afp.com:20011022:mmd--deutsch--journal--spo:1</PublicIdentifier>
+      </NewsIdentifier>
+      <NameLabel>HINTERGRUND</NameLabel>
+    </Identification>
+    <NewsManagement>
+      <NewsItemType FormalName='News' />
+      <FirstCreated>20011022T154508Z</FirstCreated>
+      <ThisRevisionCreated>20011022T154508Z</ThisRevisionCreated>
+      <Status FormalName='Usable' />
+    </NewsManagement>
+    <NewsComponent>
+      <AdministrativeMetadata>
+        <Provider>
+          <Party FormalName='AFP' />
+        </Provider>
+      </AdministrativeMetadata>
+      <DescriptiveMetadata>
+        <Language FormalName='de' />
+      </DescriptiveMetadata>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Berliner SPD f�hrt Gespr�che mit FDP und Gr�nen</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011022154450.sq80bp9h.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>INFOGRAFIK: Das Berliner Wahlergebnis</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011022113032.remo00m7.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Schwierige Koalitionsverhandlungen in Berlin</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011022124314.9hv2kozk.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Die Lieblingsfarben des Kanzlers sind Rot Gelb Gr�n</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011022134541.cmmaoim7.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>INFOGRAFIK: Wen w�hlt Wowereit?</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011022122545.hl3z2as6.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>CDU ist auch in kommunalen Rath�usern der Verlierer</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011022120205.b8sykfvu.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Gutes Abschneiden der PDS hat verschiedene Gr�nde</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011022134159.agvne048.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Ans Regieren hat sich Klaus Wowereit gew�hnt</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011021161031.1oq7qyub.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Steffel brachte CDU nicht auf Erfolgskurs</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011021165007.kt9qog9m.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Sibyll Klotz: Vollblutpolitikerin mit "Berliner Schnauze"</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011021184658.lctevest.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Mit Gysi muss weiter gerechnet werden</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011021180441.6tpvgx0y.xml' />
+      </NewsComponent>
+      <NewsComponent>
+        <NewsLines>
+          <HeadLine>Rexrodt - das Stehaufm�nnchen der Berliner FDP</HeadLine>
+        </NewsLines>
+        <NewsItemRef NewsItem='011021165558.gujrz59m.xml' />
+      </NewsComponent>
+    </NewsComponent>
+  </NewsItem>
+</NewsML>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='iso-8859-1' ?>
<!DOCTYPE NewsML SYSTEM "dtds/NewsMLv1.2.dtd" [
  <!ENTITY % nitf SYSTEM "dtds/nitf-2-5.dtd">
  %nitf;
]>
<NewsML>
  <Catalog Href='http://www.afp.com/dtd/AFPCatalog.xml' />
  <NewsEnvelope>
    <DateAndTime>20011022T154508Z</DateAndTime>
  </NewsEnvelope>
  <NewsItem>
    <Identification>
      <NewsIdentifier>
        <ProviderId>afp.com</ProviderId>
        <DateId>20011022</DateId>
        <NewsItemId>mmd--deutsch--journal--spo</NewsItemId>
        <RevisionId PreviousRevision='0' Update='N'>1</RevisionId>
        <PublicIdentifier>urn:NewsML:afp.com:20011022:mmd--deutsch--journal--spo:1</PublicIdentifier>
      </NewsIdentifier>
      <NameLabel>HINTERGRUND</NameLabel>
    </Identification>
    <NewsManagement>
      <NewsItemType FormalName='News' />
      <FirstCreated>20011022T154508Z</FirstCreated>
      <ThisRevisionCreated>20011022T154508Z</ThisRevisionCreated>
      <Status FormalName='Usable' />
    </NewsManagement>
    <NewsComponent>
      <AdministrativeMetadata>
        <Provider>
          <Party FormalName='AFP' />
        </Provider>
      </AdministrativeMetadata>
      <DescriptiveMetadata>
        <Language FormalName='de' />
      </DescriptiveMetadata>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Berliner SPD f�hrt Gespr�che mit FDP und Gr�nen</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011022154450.sq80bp9h.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>INFOGRAFIK: Das Berliner Wahlergebnis</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011022113032.remo00m7.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Schwierige Koalitionsverhandlungen in Berlin</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011022124314.9hv2kozk.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Die Lieblingsfarben des Kanzlers sind Rot Gelb Gr�n</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011022134541.cmmaoim7.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>INFOGRAFIK: Wen w�hlt Wowereit?</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011022122545.hl3z2as6.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>CDU ist auch in kommunalen Rath�usern der Verlierer</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011022120205.b8sykfvu.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Gutes Abschneiden der PDS hat verschiedene Gr�nde</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011022134159.agvne048.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Ans Regieren hat sich Klaus Wowereit gew�hnt</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011021161031.1oq7qyub.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Steffel brachte CDU nicht auf Erfolgskurs</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011021165007.kt9qog9m.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Sibyll Klotz: Vollblutpolitikerin mit "Berliner Schnauze"</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011021184658.lctevest.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Mit Gysi muss weiter gerechnet werden</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011021180441.6tpvgx0y.xml' />
      </NewsComponent>
      <NewsComponent>
        <NewsLines>
          <HeadLine>Rexrodt - das Stehaufm�nnchen der Berliner FDP</HeadLine>
        </NewsLines>
        <NewsItemRef NewsItem='011021165558.gujrz59m.xml' />
      </NewsComponent>
    </NewsComponent>
  </NewsItem>
</NewsML>

`````

### Expected (prettier)

`````xml
ERROR
`````
