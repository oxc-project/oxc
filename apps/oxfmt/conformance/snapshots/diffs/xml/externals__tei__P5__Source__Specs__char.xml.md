# externals/tei/P5/Source/Specs/char.xml

## Option 3

`````json
{"printWidth":120,"xmlWhitespaceSensitivity":"preserve","xmlQuoteAttributes":"single"}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -8,12 +8,9 @@
   <gloss versionDate='2007-06-12' xml:lang='fr'>caractère</gloss>
   <gloss versionDate='2007-05-04' xml:lang='es'>carácter</gloss>
   <gloss versionDate='2007-01-21' xml:lang='it'>carattere</gloss>
   <gloss versionDate='2023-10-02' xml:lang='ja'>文字</gloss>
-  <desc
-    versionDate='2005-01-14'
-    xml:lang='en'
-  >provides descriptive information about a character<!-- which is not
+  <desc versionDate='2005-01-14' xml:lang='en'>provides descriptive information about a character<!-- which is not
 otherwise available in the document character set-->.</desc>
   <desc versionDate='2007-12-20' xml:lang='ko'>문자에 관한 기술 정보를 제공한다.</desc>
   <desc versionDate='2007-05-02' xml:lang='zh-TW'>提供一個文字的描述性資訊。</desc>
   <desc versionDate='2008-04-05' xml:lang='ja'>文字に関する情報を示す。</desc>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec xmlns='http://www.tei-c.org/ns/1.0' ident='char' module='gaiji' xml:id='CHAR'>
  <gloss versionDate='2005-01-14' xml:lang='en'>character</gloss>
  <gloss versionDate='2007-12-20' xml:lang='ko'>문자</gloss>
  <gloss versionDate='2007-05-02' xml:lang='zh-TW'>文字</gloss>
  <gloss versionDate='2007-06-12' xml:lang='fr'>caractère</gloss>
  <gloss versionDate='2007-05-04' xml:lang='es'>carácter</gloss>
  <gloss versionDate='2007-01-21' xml:lang='it'>carattere</gloss>
  <gloss versionDate='2023-10-02' xml:lang='ja'>文字</gloss>
  <desc versionDate='2005-01-14' xml:lang='en'>provides descriptive information about a character<!-- which is not
otherwise available in the document character set-->.</desc>
  <desc versionDate='2007-12-20' xml:lang='ko'>문자에 관한 기술 정보를 제공한다.</desc>
  <desc versionDate='2007-05-02' xml:lang='zh-TW'>提供一個文字的描述性資訊。</desc>
  <desc versionDate='2008-04-05' xml:lang='ja'>文字に関する情報を示す。</desc>
  <desc versionDate='2007-06-12' xml:lang='fr'>fournit des informations descriptives sur un caractère.</desc>
  <desc versionDate='2007-05-04' xml:lang='es'>proporciona información descriptiva sobre un carácter.</desc>
  <desc versionDate='2007-01-21' xml:lang='it'>fornisce informazioni descrittive su di un carattere.</desc>
  <classes>
    <memberOf key='att.global' />
  </classes>
  <content>
    <alternate minOccurs='0' maxOccurs='unbounded'>
      <elementRef key='unicodeProp' />
      <elementRef key='unihanProp' />
      <elementRef key='localProp' />
      <elementRef key='mapping' />
      <elementRef key='figure' />
      <classRef key='model.graphicLike' />
      <classRef key='model.noteLike' />
      <classRef key='model.descLike' />
    </alternate>
  </content>
  <exemplum versionDate='2019-07-01' xml:lang='und'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='CHAR-egXML-su'>
      <char xml:id='circledU4EBA'>
        <localProp name='Name' value='CIRCLED IDEOGRAPH 4EBA' />
        <localProp name='daikanwa' value='36' />
        <unicodeProp name='Decomposition_Mapping' value='circle' />
        <mapping type='standard'>人</mapping>
      </char>
    </egXML>
  </exemplum>
  <exemplum versionDate='2019-07-01' xml:lang='fr'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='CHAR-egXML-qs'>
      <char xml:id='fr_circledU4EBA'>
        <localProp name='nom' value='IDEOGRAMME ENCADRE 4EBA' />
        <localProp name='daikanwa' value='36' />
        <unicodeProp name='Decomposition_Mapping' value='circle' />
        <mapping type='standard'>人</mapping>
      </char>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target='#D25-20' />
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec xmlns='http://www.tei-c.org/ns/1.0' ident='char' module='gaiji' xml:id='CHAR'>
  <gloss versionDate='2005-01-14' xml:lang='en'>character</gloss>
  <gloss versionDate='2007-12-20' xml:lang='ko'>문자</gloss>
  <gloss versionDate='2007-05-02' xml:lang='zh-TW'>文字</gloss>
  <gloss versionDate='2007-06-12' xml:lang='fr'>caractère</gloss>
  <gloss versionDate='2007-05-04' xml:lang='es'>carácter</gloss>
  <gloss versionDate='2007-01-21' xml:lang='it'>carattere</gloss>
  <gloss versionDate='2023-10-02' xml:lang='ja'>文字</gloss>
  <desc
    versionDate='2005-01-14'
    xml:lang='en'
  >provides descriptive information about a character<!-- which is not
otherwise available in the document character set-->.</desc>
  <desc versionDate='2007-12-20' xml:lang='ko'>문자에 관한 기술 정보를 제공한다.</desc>
  <desc versionDate='2007-05-02' xml:lang='zh-TW'>提供一個文字的描述性資訊。</desc>
  <desc versionDate='2008-04-05' xml:lang='ja'>文字に関する情報を示す。</desc>
  <desc versionDate='2007-06-12' xml:lang='fr'>fournit des informations descriptives sur un caractère.</desc>
  <desc versionDate='2007-05-04' xml:lang='es'>proporciona información descriptiva sobre un carácter.</desc>
  <desc versionDate='2007-01-21' xml:lang='it'>fornisce informazioni descrittive su di un carattere.</desc>
  <classes>
    <memberOf key='att.global' />
  </classes>
  <content>
    <alternate minOccurs='0' maxOccurs='unbounded'>
      <elementRef key='unicodeProp' />
      <elementRef key='unihanProp' />
      <elementRef key='localProp' />
      <elementRef key='mapping' />
      <elementRef key='figure' />
      <classRef key='model.graphicLike' />
      <classRef key='model.noteLike' />
      <classRef key='model.descLike' />
    </alternate>
  </content>
  <exemplum versionDate='2019-07-01' xml:lang='und'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='CHAR-egXML-su'>
      <char xml:id='circledU4EBA'>
        <localProp name='Name' value='CIRCLED IDEOGRAPH 4EBA' />
        <localProp name='daikanwa' value='36' />
        <unicodeProp name='Decomposition_Mapping' value='circle' />
        <mapping type='standard'>人</mapping>
      </char>
    </egXML>
  </exemplum>
  <exemplum versionDate='2019-07-01' xml:lang='fr'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='CHAR-egXML-qs'>
      <char xml:id='fr_circledU4EBA'>
        <localProp name='nom' value='IDEOGRAMME ENCADRE 4EBA' />
        <localProp name='daikanwa' value='36' />
        <unicodeProp name='Decomposition_Mapping' value='circle' />
        <mapping type='standard'>人</mapping>
      </char>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target='#D25-20' />
  </listRef>
</elementSpec>

`````
