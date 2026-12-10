# externals/tei/P5/Source/Specs/anyElement.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,137 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8" ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" 
+     schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<elementSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  module="tagdocs"
+  xml:id="gi-anyElement"
+  ident="anyElement"
+>
+   <desc versionDate="2016-07-01" xml:lang="en">indicates the presence
+   of any elements in a content model.</desc>
+  <desc
+    versionDate="2019-02-13"
+    xml:lang="ja"
+  >コンテンツモデル内のあらゆる要素の存在を示す。</desc>
+   <classes>     
+     <memberOf key="att.global" />
+     <memberOf key="att.repeatable" />     
+     <memberOf key="model.contentPart" />     
+   </classes>
+  <content><empty /></content>  
+  <attList org="choice">
+    <attDef ident="require">
+      <desc
+        versionDate="2016-11-28"
+        xml:lang="en"
+      >supplies a list of namespaces to one of which the
+        permitted elements must belong.</desc>
+      <desc
+        versionDate="2018-12-28"
+        xml:lang="ja"
+      >許可された要素が属していなければならない名前空間のリストを提供する。</desc>
+      <datatype minOccurs="1" maxOccurs="unbounded">
+        <dataRef key="teidata.namespace" />
+      </datatype>
+    </attDef>
+    <attDef ident="except">
+      <desc
+        versionDate="2016-11-28"
+        xml:lang="en"
+      >supplies a list of namespaces or prefixed element 
+        names which are not permitted.</desc>
+      <desc
+        versionDate="2018-12-28"
+        xml:lang="ja"
+      >許可されていない名前空間または接頭辞付きの要素名のリストを提供する。</desc>
+      <datatype minOccurs="1" maxOccurs="unbounded">
+        <dataRef key="teidata.namespaceOrName" />
+      </datatype>
+      <remarks
+        ident="anyElement-attr.except-remarks"
+        versionDate="2017-05-11"
+        xml:lang="en"
+      >
+        <p>When RELAX NG DTD Compatibility Mode is turned on,
+        validation requires that any elements which may take an
+        <att>xml:id</att> be excluded from the content of
+        <ident>anyName</ident> name classes. For normal TEI purposes,
+        this includes anything in the TEI namespace and the
+        <gi>egXML</gi> element. Default elements and namespaces to be
+        excluded are set on the <att>defaultExceptions</att> attribute
+        of the <gi>schemaSpec</gi>. <att>except</att> may be used when
+        the exceptions need to be locally specified. Element prefixes
+        must be declared using a namespace declaration on the parent
+        or an ancestor element.</p>
+      </remarks>
+      <remarks
+        ident="anyElement-attr.except-remarks"
+        versionDate="2018-12-28"
+        xml:lang="ja"
+      ><p>RELAX NG DTD互換モードが有効になっている場合、<att
+          >xml:id</att>を<ident
+          >anyName</ident>ネームクラスのコンテンツから除外する要素が必要。通常のTEIの目的では、これにはTEI名前空間と<gi
+          > egXML</gi>要素のすべてが含まれる。除外されるデフォルトの要素と名前空間は、<gi
+          >schemaSpec</gi>の<att
+          >defaultExceptions</att>属性で設定される。例外をローカルに指定する必要がある場合は、<att
+          >except</att>を使用できる。要素接頭辞は、親要素または祖先要素の名前空間宣言を使用して宣言する必要がある。</p></remarks>
+    </attDef>
+  </attList>
+   
+  <exemplum xml:lang="en">
+    <egXML
+      xmlns="http://www.tei-c.org/ns/Examples"
+      xml:id="gi-anyElement-egXML-vg"
+      source="#UND"
+    >
+      <content>
+        <anyElement except="http://www.tei-c.org/ns/1.0" />
+      </content>
+    </egXML>
+    <p>This  <gi
+      >content</gi> element permits one occurrence of any element which 
+      does not belong to the TEI namespace.</p>
+  </exemplum>
+  
+  <exemplum xml:lang="en">
+    <egXML
+      xmlns="http://www.tei-c.org/ns/Examples"
+      xml:id="gi-anyElement-egXML-dn"
+      source="#UND"
+    >
+      <content>
+        <anyElement
+          minOccurs="1"
+          maxOccurs="unbounded"
+          require="http://www.w3.org/1998/Math/MathML http://www.tei-c.org/ns/Examples/1.0"
+        />
+      </content>
+    </egXML>
+    <p>This  <gi>content</gi> element permits one or more elements which 
+      belong either to the MathML namespace or to the TEI examples namespace.</p>
+  </exemplum>
+  
+  <exemplum xml:lang="en">
+    <egXML
+      xmlns="http://www.tei-c.org/ns/Examples"
+      xml:id="gi-anyElement-egXML-xb"
+      source="#UND"
+    >
+      <content>
+        <alternate minOccurs="1" maxOccurs="unbounded">
+          <textNode />
+          <anyElement require="http://www.tei-c.org/ns/Examples/1.0" />       
+        </alternate>
+      </content>
+    </egXML>
+    <p>This  <gi>content</gi> element permits one or more children which are
+      either text nodes or elements from the TEI examples namespace. It is the equivalent of the content model <code
+      >ANY</code>
+    in an XML DTD using the TEI All schema.</p>
+  </exemplum>
+  
+ <listRef>
+    <ptr target="#TD" />
+  </listRef>
+</elementSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" 
     schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  module="tagdocs"
  xml:id="gi-anyElement"
  ident="anyElement"
>
   <desc versionDate="2016-07-01" xml:lang="en">indicates the presence
   of any elements in a content model.</desc>
  <desc
    versionDate="2019-02-13"
    xml:lang="ja"
  >コンテンツモデル内のあらゆる要素の存在を示す。</desc>
   <classes>     
     <memberOf key="att.global" />
     <memberOf key="att.repeatable" />     
     <memberOf key="model.contentPart" />     
   </classes>
  <content><empty /></content>  
  <attList org="choice">
    <attDef ident="require">
      <desc
        versionDate="2016-11-28"
        xml:lang="en"
      >supplies a list of namespaces to one of which the
        permitted elements must belong.</desc>
      <desc
        versionDate="2018-12-28"
        xml:lang="ja"
      >許可された要素が属していなければならない名前空間のリストを提供する。</desc>
      <datatype minOccurs="1" maxOccurs="unbounded">
        <dataRef key="teidata.namespace" />
      </datatype>
    </attDef>
    <attDef ident="except">
      <desc
        versionDate="2016-11-28"
        xml:lang="en"
      >supplies a list of namespaces or prefixed element 
        names which are not permitted.</desc>
      <desc
        versionDate="2018-12-28"
        xml:lang="ja"
      >許可されていない名前空間または接頭辞付きの要素名のリストを提供する。</desc>
      <datatype minOccurs="1" maxOccurs="unbounded">
        <dataRef key="teidata.namespaceOrName" />
      </datatype>
      <remarks
        ident="anyElement-attr.except-remarks"
        versionDate="2017-05-11"
        xml:lang="en"
      >
        <p>When RELAX NG DTD Compatibility Mode is turned on,
        validation requires that any elements which may take an
        <att>xml:id</att> be excluded from the content of
        <ident>anyName</ident> name classes. For normal TEI purposes,
        this includes anything in the TEI namespace and the
        <gi>egXML</gi> element. Default elements and namespaces to be
        excluded are set on the <att>defaultExceptions</att> attribute
        of the <gi>schemaSpec</gi>. <att>except</att> may be used when
        the exceptions need to be locally specified. Element prefixes
        must be declared using a namespace declaration on the parent
        or an ancestor element.</p>
      </remarks>
      <remarks
        ident="anyElement-attr.except-remarks"
        versionDate="2018-12-28"
        xml:lang="ja"
      ><p>RELAX NG DTD互換モードが有効になっている場合、<att
          >xml:id</att>を<ident
          >anyName</ident>ネームクラスのコンテンツから除外する要素が必要。通常のTEIの目的では、これにはTEI名前空間と<gi
          > egXML</gi>要素のすべてが含まれる。除外されるデフォルトの要素と名前空間は、<gi
          >schemaSpec</gi>の<att
          >defaultExceptions</att>属性で設定される。例外をローカルに指定する必要がある場合は、<att
          >except</att>を使用できる。要素接頭辞は、親要素または祖先要素の名前空間宣言を使用して宣言する必要がある。</p></remarks>
    </attDef>
  </attList>
   
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-anyElement-egXML-vg"
      source="#UND"
    >
      <content>
        <anyElement except="http://www.tei-c.org/ns/1.0" />
      </content>
    </egXML>
    <p>This  <gi
      >content</gi> element permits one occurrence of any element which 
      does not belong to the TEI namespace.</p>
  </exemplum>
  
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-anyElement-egXML-dn"
      source="#UND"
    >
      <content>
        <anyElement
          minOccurs="1"
          maxOccurs="unbounded"
          require="http://www.w3.org/1998/Math/MathML http://www.tei-c.org/ns/Examples/1.0"
        />
      </content>
    </egXML>
    <p>This  <gi>content</gi> element permits one or more elements which 
      belong either to the MathML namespace or to the TEI examples namespace.</p>
  </exemplum>
  
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-anyElement-egXML-xb"
      source="#UND"
    >
      <content>
        <alternate minOccurs="1" maxOccurs="unbounded">
          <textNode />
          <anyElement require="http://www.tei-c.org/ns/Examples/1.0" />       
        </alternate>
      </content>
    </egXML>
    <p>This  <gi>content</gi> element permits one or more children which are
      either text nodes or elements from the TEI examples namespace. It is the equivalent of the content model <code
      >ANY</code>
    in an XML DTD using the TEI All schema.</p>
  </exemplum>
  
 <listRef>
    <ptr target="#TD" />
  </listRef>
</elementSpec>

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
@@ -1,1 +1,180 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8"?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" 
+     schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<elementSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  xml:id="gi-anyElement"
+  ident="anyElement"
+  module="tagdocs">
+  <desc
+    xml:lang="en"
+    versionDate="2016-07-01">
+    indicates the presence
+   of any elements in a content model.
+  </desc>
+  <desc
+    xml:lang="ja"
+    versionDate="2019-02-13">
+    コンテンツモデル内のあらゆる要素の存在を示す。
+  </desc>
+  <classes>
+    <memberOf key="att.global"/>
+    <memberOf key="att.repeatable"/>
+    <memberOf key="model.contentPart"/>
+  </classes>
+  <content>
+    <empty/>
+  </content>
+  <attList org="choice">
+    <attDef ident="require">
+      <desc
+        xml:lang="en"
+        versionDate="2016-11-28">
+        supplies a list of namespaces to one of which the
+        permitted elements must belong.
+      </desc>
+      <desc
+        xml:lang="ja"
+        versionDate="2018-12-28">
+        許可された要素が属していなければならない名前空間のリストを提供する。
+      </desc>
+      <datatype
+        maxOccurs="unbounded"
+        minOccurs="1">
+        <dataRef key="teidata.namespace"/>
+      </datatype>
+    </attDef>
+    <attDef ident="except">
+      <desc
+        xml:lang="en"
+        versionDate="2016-11-28">
+        supplies a list of namespaces or prefixed element 
+        names which are not permitted.
+      </desc>
+      <desc
+        xml:lang="ja"
+        versionDate="2018-12-28">
+        許可されていない名前空間または接頭辞付きの要素名のリストを提供する。
+      </desc>
+      <datatype
+        maxOccurs="unbounded"
+        minOccurs="1">
+        <dataRef key="teidata.namespaceOrName"/>
+      </datatype>
+      <remarks
+        xml:lang="en"
+        ident="anyElement-attr.except-remarks"
+        versionDate="2017-05-11">
+        <p>
+          When RELAX NG DTD Compatibility Mode is turned on,
+        validation requires that any elements which may take an
+          <att>xml:id</att>
+          be excluded from the content of
+          <ident>anyName</ident>
+          name classes. For normal TEI purposes,
+        this includes anything in the TEI namespace and the
+          <gi>egXML</gi>
+          element. Default elements and namespaces to be
+        excluded are set on the
+          <att>defaultExceptions</att>
+          attribute
+        of the
+          <gi>schemaSpec</gi>
+          .
+          <att>except</att>
+          may be used when
+        the exceptions need to be locally specified. Element prefixes
+        must be declared using a namespace declaration on the parent
+        or an ancestor element.
+        </p>
+      </remarks>
+      <remarks
+        xml:lang="ja"
+        ident="anyElement-attr.except-remarks"
+        versionDate="2018-12-28">
+        <p>
+          RELAX NG DTD互換モードが有効になっている場合、
+          <att>xml:id</att>
+          を
+          <ident>anyName</ident>
+          ネームクラスのコンテンツから除外する要素が必要。通常のTEIの目的では、これにはTEI名前空間と
+          <gi>egXML</gi>
+          要素のすべてが含まれる。除外されるデフォルトの要素と名前空間は、
+          <gi>schemaSpec</gi>
+          の
+          <att>defaultExceptions</att>
+          属性で設定される。例外をローカルに指定する必要がある場合は、
+          <att>except</att>
+          を使用できる。要素接頭辞は、親要素または祖先要素の名前空間宣言を使用して宣言する必要がある。
+        </p>
+      </remarks>
+    </attDef>
+  </attList>
+
+  <exemplum xml:lang="en">
+    <egXML
+      xmlns="http://www.tei-c.org/ns/Examples"
+      xml:id="gi-anyElement-egXML-vg"
+      source="#UND">
+      <content>
+        <anyElement except="http://www.tei-c.org/ns/1.0"/>
+      </content>
+    </egXML>
+    <p>
+      This
+      <gi>content</gi>
+      element permits one occurrence of any element which 
+      does not belong to the TEI namespace.
+    </p>
+  </exemplum>
+
+  <exemplum xml:lang="en">
+    <egXML
+      xmlns="http://www.tei-c.org/ns/Examples"
+      xml:id="gi-anyElement-egXML-dn"
+      source="#UND">
+      <content>
+        <anyElement
+          maxOccurs="unbounded"
+          minOccurs="1"
+          require="http://www.w3.org/1998/Math/MathML http://www.tei-c.org/ns/Examples/1.0"/>
+      </content>
+    </egXML>
+    <p>
+      This
+      <gi>content</gi>
+      element permits one or more elements which 
+      belong either to the MathML namespace or to the TEI examples namespace.
+    </p>
+  </exemplum>
+
+  <exemplum xml:lang="en">
+    <egXML
+      xmlns="http://www.tei-c.org/ns/Examples"
+      xml:id="gi-anyElement-egXML-xb"
+      source="#UND">
+      <content>
+        <alternate
+          maxOccurs="unbounded"
+          minOccurs="1">
+          <textNode/>
+          <anyElement require="http://www.tei-c.org/ns/Examples/1.0"/>
+        </alternate>
+      </content>
+    </egXML>
+    <p>
+      This
+      <gi>content</gi>
+      element permits one or more children which are
+      either text nodes or elements from the TEI examples namespace. It is the equivalent of the
+      content model
+      <code>ANY</code>
+      in an XML DTD using the TEI All schema.
+    </p>
+  </exemplum>
+
+  <listRef>
+    <ptr target="#TD"/>
+  </listRef>
+</elementSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" 
     schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xml:id="gi-anyElement"
  ident="anyElement"
  module="tagdocs">
  <desc
    xml:lang="en"
    versionDate="2016-07-01">
    indicates the presence
   of any elements in a content model.
  </desc>
  <desc
    xml:lang="ja"
    versionDate="2019-02-13">
    コンテンツモデル内のあらゆる要素の存在を示す。
  </desc>
  <classes>
    <memberOf key="att.global"/>
    <memberOf key="att.repeatable"/>
    <memberOf key="model.contentPart"/>
  </classes>
  <content>
    <empty/>
  </content>
  <attList org="choice">
    <attDef ident="require">
      <desc
        xml:lang="en"
        versionDate="2016-11-28">
        supplies a list of namespaces to one of which the
        permitted elements must belong.
      </desc>
      <desc
        xml:lang="ja"
        versionDate="2018-12-28">
        許可された要素が属していなければならない名前空間のリストを提供する。
      </desc>
      <datatype
        maxOccurs="unbounded"
        minOccurs="1">
        <dataRef key="teidata.namespace"/>
      </datatype>
    </attDef>
    <attDef ident="except">
      <desc
        xml:lang="en"
        versionDate="2016-11-28">
        supplies a list of namespaces or prefixed element 
        names which are not permitted.
      </desc>
      <desc
        xml:lang="ja"
        versionDate="2018-12-28">
        許可されていない名前空間または接頭辞付きの要素名のリストを提供する。
      </desc>
      <datatype
        maxOccurs="unbounded"
        minOccurs="1">
        <dataRef key="teidata.namespaceOrName"/>
      </datatype>
      <remarks
        xml:lang="en"
        ident="anyElement-attr.except-remarks"
        versionDate="2017-05-11">
        <p>
          When RELAX NG DTD Compatibility Mode is turned on,
        validation requires that any elements which may take an
          <att>xml:id</att>
          be excluded from the content of
          <ident>anyName</ident>
          name classes. For normal TEI purposes,
        this includes anything in the TEI namespace and the
          <gi>egXML</gi>
          element. Default elements and namespaces to be
        excluded are set on the
          <att>defaultExceptions</att>
          attribute
        of the
          <gi>schemaSpec</gi>
          .
          <att>except</att>
          may be used when
        the exceptions need to be locally specified. Element prefixes
        must be declared using a namespace declaration on the parent
        or an ancestor element.
        </p>
      </remarks>
      <remarks
        xml:lang="ja"
        ident="anyElement-attr.except-remarks"
        versionDate="2018-12-28">
        <p>
          RELAX NG DTD互換モードが有効になっている場合、
          <att>xml:id</att>
          を
          <ident>anyName</ident>
          ネームクラスのコンテンツから除外する要素が必要。通常のTEIの目的では、これにはTEI名前空間と
          <gi>egXML</gi>
          要素のすべてが含まれる。除外されるデフォルトの要素と名前空間は、
          <gi>schemaSpec</gi>
          の
          <att>defaultExceptions</att>
          属性で設定される。例外をローカルに指定する必要がある場合は、
          <att>except</att>
          を使用できる。要素接頭辞は、親要素または祖先要素の名前空間宣言を使用して宣言する必要がある。
        </p>
      </remarks>
    </attDef>
  </attList>

  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-anyElement-egXML-vg"
      source="#UND">
      <content>
        <anyElement except="http://www.tei-c.org/ns/1.0"/>
      </content>
    </egXML>
    <p>
      This
      <gi>content</gi>
      element permits one occurrence of any element which 
      does not belong to the TEI namespace.
    </p>
  </exemplum>

  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-anyElement-egXML-dn"
      source="#UND">
      <content>
        <anyElement
          maxOccurs="unbounded"
          minOccurs="1"
          require="http://www.w3.org/1998/Math/MathML http://www.tei-c.org/ns/Examples/1.0"/>
      </content>
    </egXML>
    <p>
      This
      <gi>content</gi>
      element permits one or more elements which 
      belong either to the MathML namespace or to the TEI examples namespace.
    </p>
  </exemplum>

  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="gi-anyElement-egXML-xb"
      source="#UND">
      <content>
        <alternate
          maxOccurs="unbounded"
          minOccurs="1">
          <textNode/>
          <anyElement require="http://www.tei-c.org/ns/Examples/1.0"/>
        </alternate>
      </content>
    </egXML>
    <p>
      This
      <gi>content</gi>
      element permits one or more children which are
      either text nodes or elements from the TEI examples namespace. It is the equivalent of the
      content model
      <code>ANY</code>
      in an XML DTD using the TEI All schema.
    </p>
  </exemplum>

  <listRef>
    <ptr target="#TD"/>
  </listRef>
</elementSpec>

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
@@ -1,1 +1,104 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='UTF-8' ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" 
+     schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<elementSpec xmlns='http://www.tei-c.org/ns/1.0' module='tagdocs' xml:id='gi-anyElement' ident='anyElement'>
+  <desc versionDate='2016-07-01' xml:lang='en'>indicates the presence
+   of any elements in a content model.</desc>
+  <desc versionDate='2019-02-13' xml:lang='ja'>コンテンツモデル内のあらゆる要素の存在を示す。</desc>
+  <classes>
+    <memberOf key='att.global' />
+    <memberOf key='att.repeatable' />
+    <memberOf key='model.contentPart' />
+  </classes>
+  <content>
+    <empty />
+  </content>
+  <attList org='choice'>
+    <attDef ident='require'>
+      <desc versionDate='2016-11-28' xml:lang='en'>supplies a list of namespaces to one of which the
+        permitted elements must belong.</desc>
+      <desc
+        versionDate='2018-12-28'
+        xml:lang='ja'
+      >許可された要素が属していなければならない名前空間のリストを提供する。</desc>
+      <datatype minOccurs='1' maxOccurs='unbounded'>
+        <dataRef key='teidata.namespace' />
+      </datatype>
+    </attDef>
+    <attDef ident='except'>
+      <desc versionDate='2016-11-28' xml:lang='en'>supplies a list of namespaces or prefixed element 
+        names which are not permitted.</desc>
+      <desc
+        versionDate='2018-12-28'
+        xml:lang='ja'
+      >許可されていない名前空間または接頭辞付きの要素名のリストを提供する。</desc>
+      <datatype minOccurs='1' maxOccurs='unbounded'>
+        <dataRef key='teidata.namespaceOrName' />
+      </datatype>
+      <remarks ident='anyElement-attr.except-remarks' versionDate='2017-05-11' xml:lang='en'>
+        <p>When RELAX NG DTD Compatibility Mode is turned on,
+        validation requires that any elements which may take an
+        <att>xml:id</att> be excluded from the content of
+        <ident>anyName</ident> name classes. For normal TEI purposes,
+        this includes anything in the TEI namespace and the
+        <gi>egXML</gi> element. Default elements and namespaces to be
+        excluded are set on the <att>defaultExceptions</att> attribute
+        of the <gi>schemaSpec</gi>. <att>except</att> may be used when
+        the exceptions need to be locally specified. Element prefixes
+        must be declared using a namespace declaration on the parent
+        or an ancestor element.</p>
+      </remarks>
+      <remarks ident='anyElement-attr.except-remarks' versionDate='2018-12-28' xml:lang='ja'>
+        <p>RELAX NG DTD互換モードが有効になっている場合、<att>xml:id</att>を<ident
+        >anyName</ident>ネームクラスのコンテンツから除外する要素が必要。通常のTEIの目的では、これにはTEI名前空間と<gi
+        > egXML</gi>要素のすべてが含まれる。除外されるデフォルトの要素と名前空間は、<gi>schemaSpec</gi>の<att
+        >defaultExceptions</att>属性で設定される。例外をローカルに指定する必要がある場合は、<att
+        >except</att>を使用できる。要素接頭辞は、親要素または祖先要素の名前空間宣言を使用して宣言する必要がある。</p>
+      </remarks>
+    </attDef>
+  </attList>
+
+  <exemplum xml:lang='en'>
+    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-anyElement-egXML-vg' source='#UND'>
+      <content>
+        <anyElement except='http://www.tei-c.org/ns/1.0' />
+      </content>
+    </egXML>
+    <p>This  <gi>content</gi> element permits one occurrence of any element which 
+      does not belong to the TEI namespace.</p>
+  </exemplum>
+
+  <exemplum xml:lang='en'>
+    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-anyElement-egXML-dn' source='#UND'>
+      <content>
+        <anyElement
+          minOccurs='1'
+          maxOccurs='unbounded'
+          require='http://www.w3.org/1998/Math/MathML http://www.tei-c.org/ns/Examples/1.0'
+        />
+      </content>
+    </egXML>
+    <p>This  <gi>content</gi> element permits one or more elements which 
+      belong either to the MathML namespace or to the TEI examples namespace.</p>
+  </exemplum>
+
+  <exemplum xml:lang='en'>
+    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-anyElement-egXML-xb' source='#UND'>
+      <content>
+        <alternate minOccurs='1' maxOccurs='unbounded'>
+          <textNode />
+          <anyElement require='http://www.tei-c.org/ns/Examples/1.0' />
+        </alternate>
+      </content>
+    </egXML>
+    <p>This  <gi>content</gi> element permits one or more children which are
+      either text nodes or elements from the TEI examples namespace. It is the equivalent of the content model <code
+    >ANY</code>
+    in an XML DTD using the TEI All schema.</p>
+  </exemplum>
+
+  <listRef>
+    <ptr target='#TD' />
+  </listRef>
+</elementSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" 
     schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec xmlns='http://www.tei-c.org/ns/1.0' module='tagdocs' xml:id='gi-anyElement' ident='anyElement'>
  <desc versionDate='2016-07-01' xml:lang='en'>indicates the presence
   of any elements in a content model.</desc>
  <desc versionDate='2019-02-13' xml:lang='ja'>コンテンツモデル内のあらゆる要素の存在を示す。</desc>
  <classes>
    <memberOf key='att.global' />
    <memberOf key='att.repeatable' />
    <memberOf key='model.contentPart' />
  </classes>
  <content>
    <empty />
  </content>
  <attList org='choice'>
    <attDef ident='require'>
      <desc versionDate='2016-11-28' xml:lang='en'>supplies a list of namespaces to one of which the
        permitted elements must belong.</desc>
      <desc
        versionDate='2018-12-28'
        xml:lang='ja'
      >許可された要素が属していなければならない名前空間のリストを提供する。</desc>
      <datatype minOccurs='1' maxOccurs='unbounded'>
        <dataRef key='teidata.namespace' />
      </datatype>
    </attDef>
    <attDef ident='except'>
      <desc versionDate='2016-11-28' xml:lang='en'>supplies a list of namespaces or prefixed element 
        names which are not permitted.</desc>
      <desc
        versionDate='2018-12-28'
        xml:lang='ja'
      >許可されていない名前空間または接頭辞付きの要素名のリストを提供する。</desc>
      <datatype minOccurs='1' maxOccurs='unbounded'>
        <dataRef key='teidata.namespaceOrName' />
      </datatype>
      <remarks ident='anyElement-attr.except-remarks' versionDate='2017-05-11' xml:lang='en'>
        <p>When RELAX NG DTD Compatibility Mode is turned on,
        validation requires that any elements which may take an
        <att>xml:id</att> be excluded from the content of
        <ident>anyName</ident> name classes. For normal TEI purposes,
        this includes anything in the TEI namespace and the
        <gi>egXML</gi> element. Default elements and namespaces to be
        excluded are set on the <att>defaultExceptions</att> attribute
        of the <gi>schemaSpec</gi>. <att>except</att> may be used when
        the exceptions need to be locally specified. Element prefixes
        must be declared using a namespace declaration on the parent
        or an ancestor element.</p>
      </remarks>
      <remarks ident='anyElement-attr.except-remarks' versionDate='2018-12-28' xml:lang='ja'>
        <p>RELAX NG DTD互換モードが有効になっている場合、<att>xml:id</att>を<ident
        >anyName</ident>ネームクラスのコンテンツから除外する要素が必要。通常のTEIの目的では、これにはTEI名前空間と<gi
        > egXML</gi>要素のすべてが含まれる。除外されるデフォルトの要素と名前空間は、<gi>schemaSpec</gi>の<att
        >defaultExceptions</att>属性で設定される。例外をローカルに指定する必要がある場合は、<att
        >except</att>を使用できる。要素接頭辞は、親要素または祖先要素の名前空間宣言を使用して宣言する必要がある。</p>
      </remarks>
    </attDef>
  </attList>

  <exemplum xml:lang='en'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-anyElement-egXML-vg' source='#UND'>
      <content>
        <anyElement except='http://www.tei-c.org/ns/1.0' />
      </content>
    </egXML>
    <p>This  <gi>content</gi> element permits one occurrence of any element which 
      does not belong to the TEI namespace.</p>
  </exemplum>

  <exemplum xml:lang='en'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-anyElement-egXML-dn' source='#UND'>
      <content>
        <anyElement
          minOccurs='1'
          maxOccurs='unbounded'
          require='http://www.w3.org/1998/Math/MathML http://www.tei-c.org/ns/Examples/1.0'
        />
      </content>
    </egXML>
    <p>This  <gi>content</gi> element permits one or more elements which 
      belong either to the MathML namespace or to the TEI examples namespace.</p>
  </exemplum>

  <exemplum xml:lang='en'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='gi-anyElement-egXML-xb' source='#UND'>
      <content>
        <alternate minOccurs='1' maxOccurs='unbounded'>
          <textNode />
          <anyElement require='http://www.tei-c.org/ns/Examples/1.0' />
        </alternate>
      </content>
    </egXML>
    <p>This  <gi>content</gi> element permits one or more children which are
      either text nodes or elements from the TEI examples namespace. It is the equivalent of the content model <code
    >ANY</code>
    in an XML DTD using the TEI All schema.</p>
  </exemplum>

  <listRef>
    <ptr target='#TD' />
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
ERROR
`````
