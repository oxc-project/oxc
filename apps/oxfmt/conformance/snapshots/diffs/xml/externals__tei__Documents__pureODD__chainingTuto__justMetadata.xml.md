# externals/tei/Documents/pureODD/chainingTuto/justMetadata.xml

## Option 3

`````json
{"printWidth":120,"xmlWhitespaceSensitivity":"preserve","xmlQuoteAttributes":"single"}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -24,13 +24,10 @@
         <p>Cette specification fournit les elements de métadata utilisés par notre projet</p>
 
         <schemaSpec ident='justMetadata' start='teiHeader' source='motherODD_compiled.xml'>
           <moduleRef key='tei' />
-          <moduleRef
-            key='header'
-            include='teiHeader fileDesc titleStmt publicationStmt 
-                  sourceDesc profileDesc xenoData'
-          />
+          <moduleRef key='header' include='teiHeader fileDesc titleStmt publicationStmt 
+                  sourceDesc profileDesc xenoData' />
           <moduleRef key='namesdates' include='listPerson listPlace person place persName placeName' />
           <moduleRef key='corpus' include='particDesc settingDesc' />
           <elementRef key='title' />
           <elementRef key='p' />

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<TEI xmlns='http://www.tei-c.org/ns/1.0'>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>ODD Chaining Example - 2</title>
        <author>Lou Burnard</author>
      </titleStmt>
      <publicationStmt>
        <p>Unpublished</p>
      </publicationStmt>
      <sourceDesc>
        <p>Born digital</p>
      </sourceDesc>
    </fileDesc>
    <revisionDesc>
      <change when='2017-12-28'>First draft</change>
    </revisionDesc>
  </teiHeader>
  <text>
    <body>
      <div type='schemaSpec'>
        <head>Métadonnées du projet</head>
        <p>Cette specification fournit les elements de métadata utilisés par notre projet</p>

        <schemaSpec ident='justMetadata' start='teiHeader' source='motherODD_compiled.xml'>
          <moduleRef key='tei' />
          <moduleRef key='header' include='teiHeader fileDesc titleStmt publicationStmt 
                  sourceDesc profileDesc xenoData' />
          <moduleRef key='namesdates' include='listPerson listPlace person place persName placeName' />
          <moduleRef key='corpus' include='particDesc settingDesc' />
          <elementRef key='title' />
          <elementRef key='p' />
        </schemaSpec>
      </div>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<TEI xmlns='http://www.tei-c.org/ns/1.0'>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>ODD Chaining Example - 2</title>
        <author>Lou Burnard</author>
      </titleStmt>
      <publicationStmt>
        <p>Unpublished</p>
      </publicationStmt>
      <sourceDesc>
        <p>Born digital</p>
      </sourceDesc>
    </fileDesc>
    <revisionDesc>
      <change when='2017-12-28'>First draft</change>
    </revisionDesc>
  </teiHeader>
  <text>
    <body>
      <div type='schemaSpec'>
        <head>Métadonnées du projet</head>
        <p>Cette specification fournit les elements de métadata utilisés par notre projet</p>

        <schemaSpec ident='justMetadata' start='teiHeader' source='motherODD_compiled.xml'>
          <moduleRef key='tei' />
          <moduleRef
            key='header'
            include='teiHeader fileDesc titleStmt publicationStmt 
                  sourceDesc profileDesc xenoData'
          />
          <moduleRef key='namesdates' include='listPerson listPlace person place persName placeName' />
          <moduleRef key='corpus' include='particDesc settingDesc' />
          <elementRef key='title' />
          <elementRef key='p' />
        </schemaSpec>
      </div>
    </body>
  </text>
</TEI>

`````
