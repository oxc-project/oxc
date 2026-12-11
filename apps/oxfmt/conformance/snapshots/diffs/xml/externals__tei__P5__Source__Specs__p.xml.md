# externals/tei/P5/Source/Specs/p.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -49,10 +49,9 @@
     xml:lang="en"
   >
     <constraint>
       <sch:rule context="tei:p">
-        <sch:report
-          test="(ancestor::tei:ab or ancestor::tei:p) and
+        <sch:report test="(ancestor::tei:ab or ancestor::tei:p) and
                        not( ancestor::tei:floatingText
                           | parent::tei:exemplum
                           | parent::tei:item
                           | parent::tei:note
@@ -62,10 +61,9 @@
                           | parent::tei:said
                           | parent::tei:sp
                           | parent::tei:stage
                           | parent::tei:cell
-                          | parent::tei:figure )"
-        >
+                          | parent::tei:figure )">
           Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt;ab> elements.
         </sch:report>
       </sch:rule>
     </constraint>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  module="core"
  xml:id="gi-p"
  ident="p"
>
  <gloss versionDate="2005-01-14" xml:lang="en">paragraph</gloss>
  <gloss versionDate="2007-12-20" xml:lang="ko">문단</gloss>
  <gloss versionDate="2007-05-02" xml:lang="zh-TW">段落</gloss>
  <gloss versionDate="2009-01-06" xml:lang="fr">paragraphe</gloss>
  <gloss versionDate="2007-05-04" xml:lang="es">párrafo</gloss>
  <gloss versionDate="2007-01-21" xml:lang="it">paragrafo</gloss>
  <gloss versionDate="2016-11-24" xml:lang="de">Absatz</gloss>
  <desc versionDate="2005-01-14" xml:lang="en">marks paragraphs in prose.</desc>
  <desc versionDate="2007-12-20" xml:lang="ko">산문에서 문단을 표시한다.</desc>
  <desc versionDate="2007-05-02" xml:lang="zh-TW">標記散文的段落。</desc>
  <desc versionDate="2008-04-05" xml:lang="ja">散文の段落を示す。</desc>
  <desc
    versionDate="2009-01-06"
    xml:lang="fr"
  >marque les paragraphes dans un texte en prose.</desc>
  <desc versionDate="2007-05-04" xml:lang="es">marca párrafos en prosa.</desc>
  <desc
    versionDate="2007-01-21"
    xml:lang="it"
  >indica i paragrafi in prosa.</desc>
  <desc
    versionDate="2016-11-24"
    xml:lang="de"
  >markiert einen Absatz in einem Prosatext.</desc>
  <classes>
    <memberOf key="att.global" />
    <memberOf key="att.cmc" />
    <memberOf key="att.declaring" />
    <memberOf key="att.fragmentable" />
    <memberOf key="att.written" />
    <memberOf key="model.pLike" />
  </classes>
  <content>
    <macroRef key="macro.paraContent" />
  </content>
  <constraintSpec
    ident="abstractModel-structure-p-in-ab-or-p"
    scheme="schematron"
    xml:lang="en"
  >
    <constraint>
      <sch:rule context="tei:p">
        <sch:report test="(ancestor::tei:ab or ancestor::tei:p) and
                       not( ancestor::tei:floatingText
                          | parent::tei:exemplum
                          | parent::tei:item
                          | parent::tei:note
                          | parent::tei:q
                          | parent::tei:quote
                          | parent::tei:remarks
                          | parent::tei:said
                          | parent::tei:sp
                          | parent::tei:stage
                          | parent::tei:cell
                          | parent::tei:figure )">
          Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt;ab> elements.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <constraintSpec
    ident="abstractModel-structure-p-in-l"
    scheme="schematron"
    xml:lang="en"
  >
    <constraint>
      <sch:rule context="tei:l//tei:p">
        <sch:assert
          test="ancestor::tei:floatingText | parent::tei:figure | parent::tei:note"
        >
          Abstract model violation: Metrical lines (&lt;l> elements) may not contain higher-level structural elements such as &lt;div>, &lt;p>, or &lt;ab>, unless &lt;p> is a child of &lt;figure> or &lt;note>, or is a descendant of &lt;floatingText>.
        </sch:assert>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hr"
      source="#NJAL"
    >
      <p>Hallgerd was outside. <q>There is blood on your axe,</q> she said. <q
        >What have you
                    done?</q>
            </p>
      <p><q
        >I have now arranged that you can be married a second time,</q> replied Thjostolf.</p>
      <p><q>Then you must mean that Thorvald is dead,</q> she said.</p>
      <p><q>Yes,</q> said Thjostolf. <q
        >And now you must think up some plan for me.</q>
         </p>
    </egXML>
  </exemplum>
  <exemplum versionDate="2008-04-06" xml:lang="fr">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-dk"
      source="#fr-ex-Flaubert_Sal"
    >
      <div>
        <p
        >C'était à Mégara, faubourg de Carthage, dans les jardins d'Hamilcar.</p>
        <p
        >Les soldats qu'il avait commandés en Sicile se donnaient un grand festin pour célébrer
            le jour anniversaire de la bataille d'Eryx, et comme le maître était absent et qu'ils se
            trouvaient nombreux, ils mangeaient et ils buvaient en pleine liberté.</p>
      </div>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hk"
      source="#biblzh-tw_n17"
    ><p>我抬起頭，他打開了一扇窗戶，探出頭來。<q>先生？</q>
         </p><p><q>你要去哪。葛里葉？</q></p><p><q
        >去藥劑師那裡，先生。太太要我去，替男孩拿點東西。</q></p><p><q
        >你能不能也替我拿點東西？</q></p>ㄒㄒ
      <p><q>當然能，先生。</q> 忽然間風好像沒那麼刺骨了。 <q
        >等一下，我把它寫下來。</q>
         </p>
      </egXML>
  </exemplum>
  <listRef>
    <ptr target="#COPA" type="div2" />
    <ptr target="#DRPAL" type="div2" />
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  module="core"
  xml:id="gi-p"
  ident="p"
>
  <gloss versionDate="2005-01-14" xml:lang="en">paragraph</gloss>
  <gloss versionDate="2007-12-20" xml:lang="ko">문단</gloss>
  <gloss versionDate="2007-05-02" xml:lang="zh-TW">段落</gloss>
  <gloss versionDate="2009-01-06" xml:lang="fr">paragraphe</gloss>
  <gloss versionDate="2007-05-04" xml:lang="es">párrafo</gloss>
  <gloss versionDate="2007-01-21" xml:lang="it">paragrafo</gloss>
  <gloss versionDate="2016-11-24" xml:lang="de">Absatz</gloss>
  <desc versionDate="2005-01-14" xml:lang="en">marks paragraphs in prose.</desc>
  <desc versionDate="2007-12-20" xml:lang="ko">산문에서 문단을 표시한다.</desc>
  <desc versionDate="2007-05-02" xml:lang="zh-TW">標記散文的段落。</desc>
  <desc versionDate="2008-04-05" xml:lang="ja">散文の段落を示す。</desc>
  <desc
    versionDate="2009-01-06"
    xml:lang="fr"
  >marque les paragraphes dans un texte en prose.</desc>
  <desc versionDate="2007-05-04" xml:lang="es">marca párrafos en prosa.</desc>
  <desc
    versionDate="2007-01-21"
    xml:lang="it"
  >indica i paragrafi in prosa.</desc>
  <desc
    versionDate="2016-11-24"
    xml:lang="de"
  >markiert einen Absatz in einem Prosatext.</desc>
  <classes>
    <memberOf key="att.global" />
    <memberOf key="att.cmc" />
    <memberOf key="att.declaring" />
    <memberOf key="att.fragmentable" />
    <memberOf key="att.written" />
    <memberOf key="model.pLike" />
  </classes>
  <content>
    <macroRef key="macro.paraContent" />
  </content>
  <constraintSpec
    ident="abstractModel-structure-p-in-ab-or-p"
    scheme="schematron"
    xml:lang="en"
  >
    <constraint>
      <sch:rule context="tei:p">
        <sch:report
          test="(ancestor::tei:ab or ancestor::tei:p) and
                       not( ancestor::tei:floatingText
                          | parent::tei:exemplum
                          | parent::tei:item
                          | parent::tei:note
                          | parent::tei:q
                          | parent::tei:quote
                          | parent::tei:remarks
                          | parent::tei:said
                          | parent::tei:sp
                          | parent::tei:stage
                          | parent::tei:cell
                          | parent::tei:figure )"
        >
          Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt;ab> elements.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <constraintSpec
    ident="abstractModel-structure-p-in-l"
    scheme="schematron"
    xml:lang="en"
  >
    <constraint>
      <sch:rule context="tei:l//tei:p">
        <sch:assert
          test="ancestor::tei:floatingText | parent::tei:figure | parent::tei:note"
        >
          Abstract model violation: Metrical lines (&lt;l> elements) may not contain higher-level structural elements such as &lt;div>, &lt;p>, or &lt;ab>, unless &lt;p> is a child of &lt;figure> or &lt;note>, or is a descendant of &lt;floatingText>.
        </sch:assert>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hr"
      source="#NJAL"
    >
      <p>Hallgerd was outside. <q>There is blood on your axe,</q> she said. <q
        >What have you
                    done?</q>
            </p>
      <p><q
        >I have now arranged that you can be married a second time,</q> replied Thjostolf.</p>
      <p><q>Then you must mean that Thorvald is dead,</q> she said.</p>
      <p><q>Yes,</q> said Thjostolf. <q
        >And now you must think up some plan for me.</q>
         </p>
    </egXML>
  </exemplum>
  <exemplum versionDate="2008-04-06" xml:lang="fr">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-dk"
      source="#fr-ex-Flaubert_Sal"
    >
      <div>
        <p
        >C'était à Mégara, faubourg de Carthage, dans les jardins d'Hamilcar.</p>
        <p
        >Les soldats qu'il avait commandés en Sicile se donnaient un grand festin pour célébrer
            le jour anniversaire de la bataille d'Eryx, et comme le maître était absent et qu'ils se
            trouvaient nombreux, ils mangeaient et ils buvaient en pleine liberté.</p>
      </div>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hk"
      source="#biblzh-tw_n17"
    ><p>我抬起頭，他打開了一扇窗戶，探出頭來。<q>先生？</q>
         </p><p><q>你要去哪。葛里葉？</q></p><p><q
        >去藥劑師那裡，先生。太太要我去，替男孩拿點東西。</q></p><p><q
        >你能不能也替我拿點東西？</q></p>ㄒㄒ
      <p><q>當然能，先生。</q> 忽然間風好像沒那麼刺骨了。 <q
        >等一下，我把它寫下來。</q>
         </p>
      </egXML>
  </exemplum>
  <listRef>
    <ptr target="#COPA" type="div2" />
    <ptr target="#DRPAL" type="div2" />
  </listRef>
</elementSpec>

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
@@ -98,10 +98,9 @@
     ident="abstractModel-structure-p-in-ab-or-p"
     scheme="schematron">
     <constraint>
       <sch:rule context="tei:p">
-        <sch:report
-          test="(ancestor::tei:ab or ancestor::tei:p) and
+        <sch:report test="(ancestor::tei:ab or ancestor::tei:p) and
                        not( ancestor::tei:floatingText
                           | parent::tei:exemplum
                           | parent::tei:item
                           | parent::tei:note

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xml:id="gi-p"
  ident="p"
  module="core">
  <gloss
    xml:lang="en"
    versionDate="2005-01-14">
    paragraph
  </gloss>
  <gloss
    xml:lang="ko"
    versionDate="2007-12-20">
    문단
  </gloss>
  <gloss
    xml:lang="zh-TW"
    versionDate="2007-05-02">
    段落
  </gloss>
  <gloss
    xml:lang="fr"
    versionDate="2009-01-06">
    paragraphe
  </gloss>
  <gloss
    xml:lang="es"
    versionDate="2007-05-04">
    párrafo
  </gloss>
  <gloss
    xml:lang="it"
    versionDate="2007-01-21">
    paragrafo
  </gloss>
  <gloss
    xml:lang="de"
    versionDate="2016-11-24">
    Absatz
  </gloss>
  <desc
    xml:lang="en"
    versionDate="2005-01-14">
    marks paragraphs in prose.
  </desc>
  <desc
    xml:lang="ko"
    versionDate="2007-12-20">
    산문에서 문단을 표시한다.
  </desc>
  <desc
    xml:lang="zh-TW"
    versionDate="2007-05-02">
    標記散文的段落。
  </desc>
  <desc
    xml:lang="ja"
    versionDate="2008-04-05">
    散文の段落を示す。
  </desc>
  <desc
    xml:lang="fr"
    versionDate="2009-01-06">
    marque les paragraphes dans un texte en prose.
  </desc>
  <desc
    xml:lang="es"
    versionDate="2007-05-04">
    marca párrafos en prosa.
  </desc>
  <desc
    xml:lang="it"
    versionDate="2007-01-21">
    indica i paragrafi in prosa.
  </desc>
  <desc
    xml:lang="de"
    versionDate="2016-11-24">
    markiert einen Absatz in einem Prosatext.
  </desc>
  <classes>
    <memberOf key="att.global"/>
    <memberOf key="att.cmc"/>
    <memberOf key="att.declaring"/>
    <memberOf key="att.fragmentable"/>
    <memberOf key="att.written"/>
    <memberOf key="model.pLike"/>
  </classes>
  <content>
    <macroRef key="macro.paraContent"/>
  </content>
  <constraintSpec
    xml:lang="en"
    ident="abstractModel-structure-p-in-ab-or-p"
    scheme="schematron">
    <constraint>
      <sch:rule context="tei:p">
        <sch:report test="(ancestor::tei:ab or ancestor::tei:p) and
                       not( ancestor::tei:floatingText
                          | parent::tei:exemplum
                          | parent::tei:item
                          | parent::tei:note
                          | parent::tei:q
                          | parent::tei:quote
                          | parent::tei:remarks
                          | parent::tei:said
                          | parent::tei:sp
                          | parent::tei:stage
                          | parent::tei:cell
                          | parent::tei:figure )">
          Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt; ab> elements.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <constraintSpec
    xml:lang="en"
    ident="abstractModel-structure-p-in-l"
    scheme="schematron">
    <constraint>
      <sch:rule context="tei:l//tei:p">
        <sch:assert test="ancestor::tei:floatingText | parent::tei:figure | parent::tei:note">
          Abstract model violation: Metrical lines ( &lt; l> elements) may not contain higher-level
          structural elements such as &lt; div>, &lt; p>, or &lt; ab>, unless &lt; p> is a child of &lt; figure> or &lt; note>, or
          is a descendant of &lt; floatingText>.
        </sch:assert>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hr"
      source="#NJAL">
      <p>
        Hallgerd was outside.
        <q>There is blood on your axe,</q>
        she said.
        <q>
          What have you
                    done?
        </q>
      </p>
      <p>
        <q>I have now arranged that you can be married a second time,</q>
        replied Thjostolf.
      </p>
      <p>
        <q>Then you must mean that Thorvald is dead,</q>
        she said.
      </p>
      <p>
        <q>Yes,</q>
        said Thjostolf.
        <q>And now you must think up some plan for me.</q>
      </p>
    </egXML>
  </exemplum>
  <exemplum
    xml:lang="fr"
    versionDate="2008-04-06">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-dk"
      source="#fr-ex-Flaubert_Sal">
      <div>
        <p>C'était à Mégara, faubourg de Carthage, dans les jardins d'Hamilcar.</p>
        <p>
          Les soldats qu'il avait commandés en Sicile se donnaient un grand festin pour célébrer
            le jour anniversaire de la bataille d'Eryx, et comme le maître était absent et qu'ils se
            trouvaient nombreux, ils mangeaient et ils buvaient en pleine liberté.
        </p>
      </div>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hk"
      source="#biblzh-tw_n17">
      <p>
        我抬起頭，他打開了一扇窗戶，探出頭來。
        <q>先生？</q>
      </p>
      <p>
        <q>你要去哪。葛里葉？</q>
      </p>
      <p>
        <q>去藥劑師那裡，先生。太太要我去，替男孩拿點東西。</q>
      </p>
      <p>
        <q>你能不能也替我拿點東西？</q>
      </p>
      ㄒㄒ
      <p>
        <q>當然能，先生。</q>
        忽然間風好像沒那麼刺骨了。
        <q>等一下，我把它寫下來。</q>
      </p>
    </egXML>
  </exemplum>
  <listRef>
    <ptr
      target="#COPA"
      type="div2"/>
    <ptr
      target="#DRPAL"
      type="div2"/>
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xml:id="gi-p"
  ident="p"
  module="core">
  <gloss
    xml:lang="en"
    versionDate="2005-01-14">
    paragraph
  </gloss>
  <gloss
    xml:lang="ko"
    versionDate="2007-12-20">
    문단
  </gloss>
  <gloss
    xml:lang="zh-TW"
    versionDate="2007-05-02">
    段落
  </gloss>
  <gloss
    xml:lang="fr"
    versionDate="2009-01-06">
    paragraphe
  </gloss>
  <gloss
    xml:lang="es"
    versionDate="2007-05-04">
    párrafo
  </gloss>
  <gloss
    xml:lang="it"
    versionDate="2007-01-21">
    paragrafo
  </gloss>
  <gloss
    xml:lang="de"
    versionDate="2016-11-24">
    Absatz
  </gloss>
  <desc
    xml:lang="en"
    versionDate="2005-01-14">
    marks paragraphs in prose.
  </desc>
  <desc
    xml:lang="ko"
    versionDate="2007-12-20">
    산문에서 문단을 표시한다.
  </desc>
  <desc
    xml:lang="zh-TW"
    versionDate="2007-05-02">
    標記散文的段落。
  </desc>
  <desc
    xml:lang="ja"
    versionDate="2008-04-05">
    散文の段落を示す。
  </desc>
  <desc
    xml:lang="fr"
    versionDate="2009-01-06">
    marque les paragraphes dans un texte en prose.
  </desc>
  <desc
    xml:lang="es"
    versionDate="2007-05-04">
    marca párrafos en prosa.
  </desc>
  <desc
    xml:lang="it"
    versionDate="2007-01-21">
    indica i paragrafi in prosa.
  </desc>
  <desc
    xml:lang="de"
    versionDate="2016-11-24">
    markiert einen Absatz in einem Prosatext.
  </desc>
  <classes>
    <memberOf key="att.global"/>
    <memberOf key="att.cmc"/>
    <memberOf key="att.declaring"/>
    <memberOf key="att.fragmentable"/>
    <memberOf key="att.written"/>
    <memberOf key="model.pLike"/>
  </classes>
  <content>
    <macroRef key="macro.paraContent"/>
  </content>
  <constraintSpec
    xml:lang="en"
    ident="abstractModel-structure-p-in-ab-or-p"
    scheme="schematron">
    <constraint>
      <sch:rule context="tei:p">
        <sch:report
          test="(ancestor::tei:ab or ancestor::tei:p) and
                       not( ancestor::tei:floatingText
                          | parent::tei:exemplum
                          | parent::tei:item
                          | parent::tei:note
                          | parent::tei:q
                          | parent::tei:quote
                          | parent::tei:remarks
                          | parent::tei:said
                          | parent::tei:sp
                          | parent::tei:stage
                          | parent::tei:cell
                          | parent::tei:figure )">
          Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt; ab> elements.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <constraintSpec
    xml:lang="en"
    ident="abstractModel-structure-p-in-l"
    scheme="schematron">
    <constraint>
      <sch:rule context="tei:l//tei:p">
        <sch:assert test="ancestor::tei:floatingText | parent::tei:figure | parent::tei:note">
          Abstract model violation: Metrical lines ( &lt; l> elements) may not contain higher-level
          structural elements such as &lt; div>, &lt; p>, or &lt; ab>, unless &lt; p> is a child of &lt; figure> or &lt; note>, or
          is a descendant of &lt; floatingText>.
        </sch:assert>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hr"
      source="#NJAL">
      <p>
        Hallgerd was outside.
        <q>There is blood on your axe,</q>
        she said.
        <q>
          What have you
                    done?
        </q>
      </p>
      <p>
        <q>I have now arranged that you can be married a second time,</q>
        replied Thjostolf.
      </p>
      <p>
        <q>Then you must mean that Thorvald is dead,</q>
        she said.
      </p>
      <p>
        <q>Yes,</q>
        said Thjostolf.
        <q>And now you must think up some plan for me.</q>
      </p>
    </egXML>
  </exemplum>
  <exemplum
    xml:lang="fr"
    versionDate="2008-04-06">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-dk"
      source="#fr-ex-Flaubert_Sal">
      <div>
        <p>C'était à Mégara, faubourg de Carthage, dans les jardins d'Hamilcar.</p>
        <p>
          Les soldats qu'il avait commandés en Sicile se donnaient un grand festin pour célébrer
            le jour anniversaire de la bataille d'Eryx, et comme le maître était absent et qu'ils se
            trouvaient nombreux, ils mangeaient et ils buvaient en pleine liberté.
        </p>
      </div>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-p-egXML-hk"
      source="#biblzh-tw_n17">
      <p>
        我抬起頭，他打開了一扇窗戶，探出頭來。
        <q>先生？</q>
      </p>
      <p>
        <q>你要去哪。葛里葉？</q>
      </p>
      <p>
        <q>去藥劑師那裡，先生。太太要我去，替男孩拿點東西。</q>
      </p>
      <p>
        <q>你能不能也替我拿點東西？</q>
      </p>
      ㄒㄒ
      <p>
        <q>當然能，先生。</q>
        忽然間風好像沒那麼刺骨了。
        <q>等一下，我把它寫下來。</q>
      </p>
    </egXML>
  </exemplum>
  <listRef>
    <ptr
      target="#COPA"
      type="div2"/>
    <ptr
      target="#DRPAL"
      type="div2"/>
  </listRef>
</elementSpec>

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
@@ -36,10 +36,9 @@
   </content>
   <constraintSpec ident='abstractModel-structure-p-in-ab-or-p' scheme='schematron' xml:lang='en'>
     <constraint>
       <sch:rule context='tei:p'>
-        <sch:report
-          test='(ancestor::tei:ab or ancestor::tei:p) and
+        <sch:report test='(ancestor::tei:ab or ancestor::tei:p) and
                        not( ancestor::tei:floatingText
                           | parent::tei:exemplum
                           | parent::tei:item
                           | parent::tei:note
@@ -49,10 +48,9 @@
                           | parent::tei:said
                           | parent::tei:sp
                           | parent::tei:stage
                           | parent::tei:cell
-                          | parent::tei:figure )'
-        >
+                          | parent::tei:figure )'>
           Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt;ab> elements.
         </sch:report>
       </sch:rule>
     </constraint>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns='http://www.tei-c.org/ns/1.0'
  xmlns:sch='http://purl.oclc.org/dsdl/schematron'
  module='core'
  xml:id='gi-p'
  ident='p'
>
  <gloss versionDate='2005-01-14' xml:lang='en'>paragraph</gloss>
  <gloss versionDate='2007-12-20' xml:lang='ko'>문단</gloss>
  <gloss versionDate='2007-05-02' xml:lang='zh-TW'>段落</gloss>
  <gloss versionDate='2009-01-06' xml:lang='fr'>paragraphe</gloss>
  <gloss versionDate='2007-05-04' xml:lang='es'>párrafo</gloss>
  <gloss versionDate='2007-01-21' xml:lang='it'>paragrafo</gloss>
  <gloss versionDate='2016-11-24' xml:lang='de'>Absatz</gloss>
  <desc versionDate='2005-01-14' xml:lang='en'>marks paragraphs in prose.</desc>
  <desc versionDate='2007-12-20' xml:lang='ko'>산문에서 문단을 표시한다.</desc>
  <desc versionDate='2007-05-02' xml:lang='zh-TW'>標記散文的段落。</desc>
  <desc versionDate='2008-04-05' xml:lang='ja'>散文の段落を示す。</desc>
  <desc versionDate='2009-01-06' xml:lang='fr'>marque les paragraphes dans un texte en prose.</desc>
  <desc versionDate='2007-05-04' xml:lang='es'>marca párrafos en prosa.</desc>
  <desc versionDate='2007-01-21' xml:lang='it'>indica i paragrafi in prosa.</desc>
  <desc versionDate='2016-11-24' xml:lang='de'>markiert einen Absatz in einem Prosatext.</desc>
  <classes>
    <memberOf key='att.global' />
    <memberOf key='att.cmc' />
    <memberOf key='att.declaring' />
    <memberOf key='att.fragmentable' />
    <memberOf key='att.written' />
    <memberOf key='model.pLike' />
  </classes>
  <content>
    <macroRef key='macro.paraContent' />
  </content>
  <constraintSpec ident='abstractModel-structure-p-in-ab-or-p' scheme='schematron' xml:lang='en'>
    <constraint>
      <sch:rule context='tei:p'>
        <sch:report test='(ancestor::tei:ab or ancestor::tei:p) and
                       not( ancestor::tei:floatingText
                          | parent::tei:exemplum
                          | parent::tei:item
                          | parent::tei:note
                          | parent::tei:q
                          | parent::tei:quote
                          | parent::tei:remarks
                          | parent::tei:said
                          | parent::tei:sp
                          | parent::tei:stage
                          | parent::tei:cell
                          | parent::tei:figure )'>
          Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt;ab> elements.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <constraintSpec ident='abstractModel-structure-p-in-l' scheme='schematron' xml:lang='en'>
    <constraint>
      <sch:rule context='tei:l//tei:p'>
        <sch:assert test='ancestor::tei:floatingText | parent::tei:figure | parent::tei:note'>
          Abstract model violation: Metrical lines (&lt;l> elements) may not contain higher-level structural elements such as &lt;div>, &lt;p>, or &lt;ab>, unless &lt;p> is a child of &lt;figure> or &lt;note>, or is a descendant of &lt;floatingText>.
        </sch:assert>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang='en'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-p-egXML-hr' source='#NJAL'>
      <p>Hallgerd was outside. <q>There is blood on your axe,</q> she said. <q>What have you
                    done?</q>
            </p>
      <p><q>I have now arranged that you can be married a second time,</q> replied Thjostolf.</p>
      <p><q>Then you must mean that Thorvald is dead,</q> she said.</p>
      <p><q>Yes,</q> said Thjostolf. <q>And now you must think up some plan for me.</q>
         </p>
    </egXML>
  </exemplum>
  <exemplum versionDate='2008-04-06' xml:lang='fr'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-p-egXML-dk' source='#fr-ex-Flaubert_Sal'>
      <div>
        <p>C'était à Mégara, faubourg de Carthage, dans les jardins d'Hamilcar.</p>
        <p>Les soldats qu'il avait commandés en Sicile se donnaient un grand festin pour célébrer
            le jour anniversaire de la bataille d'Eryx, et comme le maître était absent et qu'ils se
            trouvaient nombreux, ils mangeaient et ils buvaient en pleine liberté.</p>
      </div>
    </egXML>
  </exemplum>
  <exemplum xml:lang='zh-TW'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-p-egXML-hk' source='#biblzh-tw_n17'><p
    >我抬起頭，他打開了一扇窗戶，探出頭來。<q>先生？</q>
         </p><p>
      <q>你要去哪。葛里葉？</q>
    </p><p>
      <q>去藥劑師那裡，先生。太太要我去，替男孩拿點東西。</q>
    </p><p>
      <q>你能不能也替我拿點東西？</q>
    </p>ㄒㄒ
      <p><q>當然能，先生。</q> 忽然間風好像沒那麼刺骨了。 <q>等一下，我把它寫下來。</q>
         </p>
      </egXML>
  </exemplum>
  <listRef>
    <ptr target='#COPA' type='div2' />
    <ptr target='#DRPAL' type='div2' />
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns='http://www.tei-c.org/ns/1.0'
  xmlns:sch='http://purl.oclc.org/dsdl/schematron'
  module='core'
  xml:id='gi-p'
  ident='p'
>
  <gloss versionDate='2005-01-14' xml:lang='en'>paragraph</gloss>
  <gloss versionDate='2007-12-20' xml:lang='ko'>문단</gloss>
  <gloss versionDate='2007-05-02' xml:lang='zh-TW'>段落</gloss>
  <gloss versionDate='2009-01-06' xml:lang='fr'>paragraphe</gloss>
  <gloss versionDate='2007-05-04' xml:lang='es'>párrafo</gloss>
  <gloss versionDate='2007-01-21' xml:lang='it'>paragrafo</gloss>
  <gloss versionDate='2016-11-24' xml:lang='de'>Absatz</gloss>
  <desc versionDate='2005-01-14' xml:lang='en'>marks paragraphs in prose.</desc>
  <desc versionDate='2007-12-20' xml:lang='ko'>산문에서 문단을 표시한다.</desc>
  <desc versionDate='2007-05-02' xml:lang='zh-TW'>標記散文的段落。</desc>
  <desc versionDate='2008-04-05' xml:lang='ja'>散文の段落を示す。</desc>
  <desc versionDate='2009-01-06' xml:lang='fr'>marque les paragraphes dans un texte en prose.</desc>
  <desc versionDate='2007-05-04' xml:lang='es'>marca párrafos en prosa.</desc>
  <desc versionDate='2007-01-21' xml:lang='it'>indica i paragrafi in prosa.</desc>
  <desc versionDate='2016-11-24' xml:lang='de'>markiert einen Absatz in einem Prosatext.</desc>
  <classes>
    <memberOf key='att.global' />
    <memberOf key='att.cmc' />
    <memberOf key='att.declaring' />
    <memberOf key='att.fragmentable' />
    <memberOf key='att.written' />
    <memberOf key='model.pLike' />
  </classes>
  <content>
    <macroRef key='macro.paraContent' />
  </content>
  <constraintSpec ident='abstractModel-structure-p-in-ab-or-p' scheme='schematron' xml:lang='en'>
    <constraint>
      <sch:rule context='tei:p'>
        <sch:report
          test='(ancestor::tei:ab or ancestor::tei:p) and
                       not( ancestor::tei:floatingText
                          | parent::tei:exemplum
                          | parent::tei:item
                          | parent::tei:note
                          | parent::tei:q
                          | parent::tei:quote
                          | parent::tei:remarks
                          | parent::tei:said
                          | parent::tei:sp
                          | parent::tei:stage
                          | parent::tei:cell
                          | parent::tei:figure )'
        >
          Abstract model violation: Paragraphs may not occur inside other paragraphs or &lt;ab> elements.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <constraintSpec ident='abstractModel-structure-p-in-l' scheme='schematron' xml:lang='en'>
    <constraint>
      <sch:rule context='tei:l//tei:p'>
        <sch:assert test='ancestor::tei:floatingText | parent::tei:figure | parent::tei:note'>
          Abstract model violation: Metrical lines (&lt;l> elements) may not contain higher-level structural elements such as &lt;div>, &lt;p>, or &lt;ab>, unless &lt;p> is a child of &lt;figure> or &lt;note>, or is a descendant of &lt;floatingText>.
        </sch:assert>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang='en'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-p-egXML-hr' source='#NJAL'>
      <p>Hallgerd was outside. <q>There is blood on your axe,</q> she said. <q>What have you
                    done?</q>
            </p>
      <p><q>I have now arranged that you can be married a second time,</q> replied Thjostolf.</p>
      <p><q>Then you must mean that Thorvald is dead,</q> she said.</p>
      <p><q>Yes,</q> said Thjostolf. <q>And now you must think up some plan for me.</q>
         </p>
    </egXML>
  </exemplum>
  <exemplum versionDate='2008-04-06' xml:lang='fr'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-p-egXML-dk' source='#fr-ex-Flaubert_Sal'>
      <div>
        <p>C'était à Mégara, faubourg de Carthage, dans les jardins d'Hamilcar.</p>
        <p>Les soldats qu'il avait commandés en Sicile se donnaient un grand festin pour célébrer
            le jour anniversaire de la bataille d'Eryx, et comme le maître était absent et qu'ils se
            trouvaient nombreux, ils mangeaient et ils buvaient en pleine liberté.</p>
      </div>
    </egXML>
  </exemplum>
  <exemplum xml:lang='zh-TW'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-p-egXML-hk' source='#biblzh-tw_n17'><p
    >我抬起頭，他打開了一扇窗戶，探出頭來。<q>先生？</q>
         </p><p>
      <q>你要去哪。葛里葉？</q>
    </p><p>
      <q>去藥劑師那裡，先生。太太要我去，替男孩拿點東西。</q>
    </p><p>
      <q>你能不能也替我拿點東西？</q>
    </p>ㄒㄒ
      <p><q>當然能，先生。</q> 忽然間風好像沒那麼刺骨了。 <q>等一下，我把它寫下來。</q>
         </p>
      </egXML>
  </exemplum>
  <listRef>
    <ptr target='#COPA' type='div2' />
    <ptr target='#DRPAL' type='div2' />
  </listRef>
</elementSpec>

`````
