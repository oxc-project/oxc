# externals/tei/Documents/oldODDmanual/examples/macros.xml

## Option 3

`````json
{"printWidth":120,"xmlWhitespaceSensitivity":"preserve","xmlQuoteAttributes":"single"}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -84,10 +84,9 @@
 <rng:param name="maxInclusive">1</rng:param>
 </rng:data>]]></tei:input></tei:item>
   <tei:label>data.sex</tei:label>
   <tei:item>defines the range of attribute values used to identify human or
-animal sex<tei:input
-  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
+animal sex<tei:input><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
       <rng:value>0</rng:value>
       <rng:value>1</rng:value>
       <rng:value>2</rng:value>
       <rng:value>9</rng:value>
@@ -109,18 +108,16 @@
       </rng:data>
     </rng:choice>]]></tei:input></tei:item>
   <tei:label>data.truthValue</tei:label>
   <tei:item>defines the range of attribute values used to express a truth
-value<tei:input
-  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
+value<tei:input><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
       <rng:data type="boolean"/>
 <!--      <rng:value>unknown</rng:value>
       <rng:value>unspecified</rng:value>-->
     </rng:choice>]]></tei:input></tei:item>
   <tei:label>data.word</tei:label>
   <tei:item>defines the range of attribute values expressed as a single
-  word or token<tei:input
-  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token">
+  word or token<tei:input><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token">
       <rng:param name="pattern">(\p{L}|\p{N}|\p{P}|\p{S})+</rng:param>
     </rng:data>]]></tei:input></tei:item>
   <tei:label>data.words</tei:label>
   <tei:item>defines the range of attribute values expressed as a
@@ -131,10 +128,9 @@
       </rng:oneOrMore>
     </rng:list>]]></tei:input></tei:item>
   <tei:label>data.xTruthValue</tei:label>
   <tei:item>defines the range of attribute values used to express a truth
-value which may be unknown<tei:input
-  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
+value which may be unknown<tei:input><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
       <rng:data type="boolean"/>
       <rng:value>unknown</rng:value>
       <rng:value>inapplicable</rng:value>
     </rng:choice>]]></tei:input></tei:item>
@@ -211,10 +207,9 @@
   <tei:label>macro.bodyPart.pre</tei:label>
   <tei:item>groups together a sequence of declarations which are used in
   the definition of macro.bodyPart.main,
   which is itself used in the defintion of the body
-  element<tei:input
-  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
+  element<tei:input><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
       <rng:ref name="divGen"/>
       <rng:zeroOrMore>
         <rng:ref name="model.global"/>
       </rng:zeroOrMore>
@@ -227,10 +222,9 @@
   ><![CDATA[<rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="model.common"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.drama"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.spoken"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.dictionaries"/>]]></tei:input></tei:item>
   <tei:label>macro.componentSeq</tei:label>
   <tei:item>defines a sequence of component-level elements (such as paragraphs
 or lists) which can occur directly within text divisions and in similar
-positions.<tei:input
-  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
+positions.<tei:input><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
       <rng:choice>
 	<rng:group>
 	  <rng:ref name="macro.component"/>
 	</rng:group>
@@ -258,10 +252,9 @@
       </rng:optional>
     </rng:group>]]></tei:input></tei:item>
   <tei:label>macro.glossSeq</tei:label>
   <tei:item>defines a sequence of descriptive or identifying elements
-which characterize a markup object.<tei:input
-  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">
+which characterize a markup object.<tei:input><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">
       <rng:optional><rng:ref name="altIdent"/></rng:optional>
       <rng:zeroOrMore><rng:ref name="equiv"/></rng:zeroOrMore>
       <rng:zeroOrMore><rng:ref name="gloss"/></rng:zeroOrMore>
       <rng:zeroOrMore><rng:ref name="desc"/></rng:zeroOrMore>
@@ -294,10 +287,9 @@
   <tei:label>macro.specialPara</tei:label>
   <tei:item>defines the content model of elements such as notes or list items,
 which either contain a series of component-level elements or else have
 the same structure as a paragraph, containing a series of phrase-level
-and inter-level elements.<tei:input
-  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
+and inter-level elements.<tei:input><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
       <rng:choice>
         <rng:text/>
         <rng:ref name="model.gLike"/>
         <rng:ref name="model.phrase"/>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<tei:glossList xmlns:tei='http://www.tei-c.org/ns/1.0'>
  <tei:label>data.certainty</tei:label>
  <tei:item>defines the range of attribute values expressing a degree of certainty<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:value>high</rng:value>
      <rng:value>medium</rng:value>
      <rng:value>low</rng:value>
      <rng:value>unknown</rng:value>
<!-- data.probability -->
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.code</tei:label>
  <tei:item>defines the range of attribute values expressing a coded value
by means of  a pointer to some other element which contains a
definition for it.<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="anyURI"/>]]></tei:input></tei:item>
  <tei:label>data.count</tei:label>
  <tei:item>defines the range of attribute values used for a non-negative
integer value used as a count<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="nonNegativeInteger"/>]]></tei:input></tei:item>
  <tei:label>data.duration</tei:label>
  <tei:item>defines the range of attribute values available for
representation of a duration in time<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="duration"/>]]></tei:input></tei:item>
  <tei:label>data.enumerated</tei:label>
  <tei:item>defines the range of attribute values expressed as a single
word or token taken from a list of documented possibilities<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token"/>]]></tei:input></tei:item>
  <tei:label>data.key</tei:label>
  <tei:item>defines the range of attribute values expressing a coded value
by means of an arbitrary identifier, typically taken from a set of
externally-defined possibilities<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="string"/>]]></tei:input></tei:item>
  <tei:label>data.language</tei:label>
  <tei:item>defines the range of attribute values used to identify a
particular combination of human language and writing system<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="language"/>]]></tei:input></tei:item>
  <tei:label>data.name</tei:label>
  <tei:item>defines the range of attribute values expressed as an XML name
or identifier<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="Name"/>]]></tei:input></tei:item>
  <tei:label>data.names</tei:label>
  <tei:item>defines the range of attribute values expressed as a
whitespace-separated list of single words or tokens<tei:input
  ><![CDATA[<rng:list xmlns:rng="http://relaxng.org/ns/structure/1.0">
<rng:oneOrMore>
       <rng:ref name="data.name"/>
</rng:oneOrMore>    </rng:list>]]></tei:input></tei:item>
  <tei:label>data.namespace</tei:label>
  <tei:item>defines the range of attribute values used to indicate XML namespaces as defined by the W3C 
  Namespaces in XML technical recommendation<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="anyURI"/>]]></tei:input></tei:item>
  <tei:label>data.numeric</tei:label>
  <tei:item>defines the range of attribute values used for numeric values<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
    <rng:data type="double"/>
    <rng:data type="decimal"/>
  </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.outputMeasurement</tei:label>
  <tei:item>defines a range of values for use in specifying the size of an
  object that is intended for display on the web<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token">
      <rng:param name="pattern">[\-+]?\d+(\.\d+)?(%|cm|mm|in|pt|pc|px|em|ex|gd|rem|vw|vh|vm)</rng:param>
    </rng:data>]]></tei:input></tei:item>
  <tei:label>data.pattern</tei:label>
  <tei:item>defines a range of attribute values expressed as a regular expression<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token"/>]]></tei:input></tei:item>
  <tei:label>data.pointer</tei:label>
  <tei:item>defines the range of attribute values used to provide a single pointer to any other
resource, either within the current document or elsewhere<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="anyURI"/>]]></tei:input></tei:item>
  <tei:label>data.pointers</tei:label>
  <tei:item>defines the range of attribute values used to provide a list of pointers to  other
resources, either within the current document or elsewhere<tei:input
  ><![CDATA[<rng:list xmlns:rng="http://relaxng.org/ns/structure/1.0">
<rng:oneOrMore>
    <rng:ref name="data.pointer"/>
</rng:oneOrMore>
</rng:list>]]></tei:input></tei:item>
  <tei:label>data.probability</tei:label>
  <tei:item>defines the range of attribute values expressing a probability<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="double">
<rng:param name="minInclusive">0</rng:param>
<rng:param name="maxInclusive">1</rng:param>
</rng:data>]]></tei:input></tei:item>
  <tei:label>data.sex</tei:label>
  <tei:item>defines the range of attribute values used to identify human or
animal sex<tei:input><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:value>0</rng:value>
      <rng:value>1</rng:value>
      <rng:value>2</rng:value>
      <rng:value>9</rng:value>
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.temporal</tei:label>
  <tei:item>defines the range of attribute values expressing a temporal
    expression such as a date, a time, or a combination of them<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:data type="date"/>
      <rng:data type="gYear"/>
      <rng:data type="gMonth"/>
      <rng:data type="gDay"/>
      <rng:data type="gYearMonth"/>
      <rng:data type="gMonthDay"/>
      <rng:data type="time"/>
      <rng:data type="dateTime"/>
      <rng:data type="token">
	<rng:param name="pattern">(-?[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T)?([01][0-9]|2[0-3])(:[0-5][0-9])?(Z|[+\-]((0[0-9]|1[0-3]):[0-5][0-9]|14:00))?</rng:param>
      </rng:data>
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.truthValue</tei:label>
  <tei:item>defines the range of attribute values used to express a truth
value<tei:input><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:data type="boolean"/>
<!--      <rng:value>unknown</rng:value>
      <rng:value>unspecified</rng:value>-->
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.word</tei:label>
  <tei:item>defines the range of attribute values expressed as a single
  word or token<tei:input><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token">
      <rng:param name="pattern">(\p{L}|\p{N}|\p{P}|\p{S})+</rng:param>
    </rng:data>]]></tei:input></tei:item>
  <tei:label>data.words</tei:label>
  <tei:item>defines the range of attribute values expressed as a
  whitespace-separated list of single words or tokens<tei:input
  ><![CDATA[<rng:list xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:oneOrMore>
	<rng:ref name="data.word"/>
      </rng:oneOrMore>
    </rng:list>]]></tei:input></tei:item>
  <tei:label>data.xTruthValue</tei:label>
  <tei:item>defines the range of attribute values used to express a truth
value which may be unknown<tei:input><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:data type="boolean"/>
      <rng:value>unknown</rng:value>
      <rng:value>inapplicable</rng:value>
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.div</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:ref name="div"/>
      <rng:zeroOrMore>
	<rng:choice>
	  <rng:ref name="div"/>
	  <rng:ref name="divGen"/>
	  <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	    <rng:ref name="model.global"/>
	  </rng:group>
	</rng:choice>
      </rng:zeroOrMore>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.div0</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:ref name="div0"/>
      <rng:zeroOrMore>
	<rng:choice>
	  <rng:ref name="div0"/>
	  <rng:ref name="divGen"/>
	  <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	    <rng:ref name="model.global"/>
	  </rng:group>
	</rng:choice>
      </rng:zeroOrMore>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.div1</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:ref name="div1"/>
      <rng:zeroOrMore>
	<rng:choice>
	  <rng:ref name="div1"/>
	  <rng:ref name="divGen"/>
	  <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	    <rng:ref name="model.global"/>
	  </rng:group>
	</rng:choice>
      </rng:zeroOrMore>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.main</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of the body element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	<rng:ref name="macro.bodyPart.pre"/>
      </rng:group>
      <rng:choice>
	<rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	  <rng:ref name="macro.bodyPart.div"/>
	</rng:group>
	<rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	  <rng:ref name="macro.bodyPart.div0"/>
	</rng:group>
	<rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	  <rng:ref name="macro.bodyPart.div1"/>
	</rng:group>
      </rng:choice>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.pre</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:ref name="divGen"/>
      <rng:zeroOrMore>
        <rng:ref name="model.global"/>
      </rng:zeroOrMore>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.component</tei:label>
  <tei:item>defines the set of component-level elements for use with the mixed
or general base; these are elements which can appear directly within
text bodies or text divisions.
 <tei:input
  ><![CDATA[<rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="model.common"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.drama"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.spoken"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.dictionaries"/>]]></tei:input></tei:item>
  <tei:label>macro.componentSeq</tei:label>
  <tei:item>defines a sequence of component-level elements (such as paragraphs
or lists) which can occur directly within text divisions and in similar
positions.<tei:input><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
	<rng:group>
	  <rng:ref name="macro.component"/>
	</rng:group>
	<rng:group>
	  <rng:ref name="model.global"/>
	</rng:group>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.fileDescPart</tei:label>
  <tei:item>groups elements which occur inside fileDesc and biblFull<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:ref name="titleStmt"/>
      <rng:optional>
	<rng:ref name="editionStmt"/>
      </rng:optional>
      <rng:optional>
	<rng:ref name="extent"/>
      </rng:optional>
      <rng:ref name="publicationStmt"/>
      <rng:optional>
	<rng:ref name="seriesStmt"/>
      </rng:optional>
      <rng:optional>
	<rng:ref name="notesStmt"/>
      </rng:optional>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.glossSeq</tei:label>
  <tei:item>defines a sequence of descriptive or identifying elements
which characterize a markup object.<tei:input><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:optional><rng:ref name="altIdent"/></rng:optional>
      <rng:zeroOrMore><rng:ref name="equiv"/></rng:zeroOrMore>
      <rng:zeroOrMore><rng:ref name="gloss"/></rng:zeroOrMore>
      <rng:zeroOrMore><rng:ref name="desc"/></rng:zeroOrMore>
     </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.paraContent</tei:label>
  <tei:item>defines the content of paragraphs and similar elements.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
        <rng:text/>
        <rng:ref name="model.gLike"/>
        <rng:ref name="model.phrase"/>
        <rng:ref name="model.inter"/>
        <rng:ref name="model.global"/>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.phraseSeq</tei:label>
  <tei:item>defines a sequence of character data and phrase-level elements.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
<!--      <rng:ref name="macro.phrasegroup"/>-->
    <rng:choice>
     <rng:text/>
     <rng:ref name="model.gLike"/>
     <rng:ref name="model.phrase"/>
     <rng:ref name="model.global"/>
    </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.schemapattern</tei:label>
  <tei:item>A pattern to match elements from the chosen schema language<tei:input
  ><![CDATA[<rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/>]]></tei:input></tei:item>
  <tei:label>macro.specialPara</tei:label>
  <tei:item>defines the content model of elements such as notes or list items,
which either contain a series of component-level elements or else have
the same structure as a paragraph, containing a series of phrase-level
and inter-level elements.<tei:input><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
        <rng:text/>
        <rng:ref name="model.gLike"/>
        <rng:ref name="model.phrase"/>
        <rng:ref name="model.inter"/>
        <rng:ref name="model.divPart"/>
        <rng:ref name="model.global"/>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.xtext</tei:label>
  <tei:item>defines a sequence of character data and gaiji elements.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
	<rng:text/>
	<rng:ref name="model.gLike"/>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
</tei:glossList>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<tei:glossList xmlns:tei='http://www.tei-c.org/ns/1.0'>
  <tei:label>data.certainty</tei:label>
  <tei:item>defines the range of attribute values expressing a degree of certainty<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:value>high</rng:value>
      <rng:value>medium</rng:value>
      <rng:value>low</rng:value>
      <rng:value>unknown</rng:value>
<!-- data.probability -->
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.code</tei:label>
  <tei:item>defines the range of attribute values expressing a coded value
by means of  a pointer to some other element which contains a
definition for it.<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="anyURI"/>]]></tei:input></tei:item>
  <tei:label>data.count</tei:label>
  <tei:item>defines the range of attribute values used for a non-negative
integer value used as a count<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="nonNegativeInteger"/>]]></tei:input></tei:item>
  <tei:label>data.duration</tei:label>
  <tei:item>defines the range of attribute values available for
representation of a duration in time<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="duration"/>]]></tei:input></tei:item>
  <tei:label>data.enumerated</tei:label>
  <tei:item>defines the range of attribute values expressed as a single
word or token taken from a list of documented possibilities<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token"/>]]></tei:input></tei:item>
  <tei:label>data.key</tei:label>
  <tei:item>defines the range of attribute values expressing a coded value
by means of an arbitrary identifier, typically taken from a set of
externally-defined possibilities<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="string"/>]]></tei:input></tei:item>
  <tei:label>data.language</tei:label>
  <tei:item>defines the range of attribute values used to identify a
particular combination of human language and writing system<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="language"/>]]></tei:input></tei:item>
  <tei:label>data.name</tei:label>
  <tei:item>defines the range of attribute values expressed as an XML name
or identifier<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="Name"/>]]></tei:input></tei:item>
  <tei:label>data.names</tei:label>
  <tei:item>defines the range of attribute values expressed as a
whitespace-separated list of single words or tokens<tei:input
  ><![CDATA[<rng:list xmlns:rng="http://relaxng.org/ns/structure/1.0">
<rng:oneOrMore>
       <rng:ref name="data.name"/>
</rng:oneOrMore>    </rng:list>]]></tei:input></tei:item>
  <tei:label>data.namespace</tei:label>
  <tei:item>defines the range of attribute values used to indicate XML namespaces as defined by the W3C 
  Namespaces in XML technical recommendation<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="anyURI"/>]]></tei:input></tei:item>
  <tei:label>data.numeric</tei:label>
  <tei:item>defines the range of attribute values used for numeric values<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
    <rng:data type="double"/>
    <rng:data type="decimal"/>
  </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.outputMeasurement</tei:label>
  <tei:item>defines a range of values for use in specifying the size of an
  object that is intended for display on the web<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token">
      <rng:param name="pattern">[\-+]?\d+(\.\d+)?(%|cm|mm|in|pt|pc|px|em|ex|gd|rem|vw|vh|vm)</rng:param>
    </rng:data>]]></tei:input></tei:item>
  <tei:label>data.pattern</tei:label>
  <tei:item>defines a range of attribute values expressed as a regular expression<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token"/>]]></tei:input></tei:item>
  <tei:label>data.pointer</tei:label>
  <tei:item>defines the range of attribute values used to provide a single pointer to any other
resource, either within the current document or elsewhere<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="anyURI"/>]]></tei:input></tei:item>
  <tei:label>data.pointers</tei:label>
  <tei:item>defines the range of attribute values used to provide a list of pointers to  other
resources, either within the current document or elsewhere<tei:input
  ><![CDATA[<rng:list xmlns:rng="http://relaxng.org/ns/structure/1.0">
<rng:oneOrMore>
    <rng:ref name="data.pointer"/>
</rng:oneOrMore>
</rng:list>]]></tei:input></tei:item>
  <tei:label>data.probability</tei:label>
  <tei:item>defines the range of attribute values expressing a probability<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="double">
<rng:param name="minInclusive">0</rng:param>
<rng:param name="maxInclusive">1</rng:param>
</rng:data>]]></tei:input></tei:item>
  <tei:label>data.sex</tei:label>
  <tei:item>defines the range of attribute values used to identify human or
animal sex<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:value>0</rng:value>
      <rng:value>1</rng:value>
      <rng:value>2</rng:value>
      <rng:value>9</rng:value>
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.temporal</tei:label>
  <tei:item>defines the range of attribute values expressing a temporal
    expression such as a date, a time, or a combination of them<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:data type="date"/>
      <rng:data type="gYear"/>
      <rng:data type="gMonth"/>
      <rng:data type="gDay"/>
      <rng:data type="gYearMonth"/>
      <rng:data type="gMonthDay"/>
      <rng:data type="time"/>
      <rng:data type="dateTime"/>
      <rng:data type="token">
	<rng:param name="pattern">(-?[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T)?([01][0-9]|2[0-3])(:[0-5][0-9])?(Z|[+\-]((0[0-9]|1[0-3]):[0-5][0-9]|14:00))?</rng:param>
      </rng:data>
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.truthValue</tei:label>
  <tei:item>defines the range of attribute values used to express a truth
value<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:data type="boolean"/>
<!--      <rng:value>unknown</rng:value>
      <rng:value>unspecified</rng:value>-->
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>data.word</tei:label>
  <tei:item>defines the range of attribute values expressed as a single
  word or token<tei:input
  ><![CDATA[<rng:data xmlns:rng="http://relaxng.org/ns/structure/1.0" type="token">
      <rng:param name="pattern">(\p{L}|\p{N}|\p{P}|\p{S})+</rng:param>
    </rng:data>]]></tei:input></tei:item>
  <tei:label>data.words</tei:label>
  <tei:item>defines the range of attribute values expressed as a
  whitespace-separated list of single words or tokens<tei:input
  ><![CDATA[<rng:list xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:oneOrMore>
	<rng:ref name="data.word"/>
      </rng:oneOrMore>
    </rng:list>]]></tei:input></tei:item>
  <tei:label>data.xTruthValue</tei:label>
  <tei:item>defines the range of attribute values used to express a truth
value which may be unknown<tei:input
  ><![CDATA[<rng:choice xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:data type="boolean"/>
      <rng:value>unknown</rng:value>
      <rng:value>inapplicable</rng:value>
    </rng:choice>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.div</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:ref name="div"/>
      <rng:zeroOrMore>
	<rng:choice>
	  <rng:ref name="div"/>
	  <rng:ref name="divGen"/>
	  <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	    <rng:ref name="model.global"/>
	  </rng:group>
	</rng:choice>
      </rng:zeroOrMore>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.div0</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:ref name="div0"/>
      <rng:zeroOrMore>
	<rng:choice>
	  <rng:ref name="div0"/>
	  <rng:ref name="divGen"/>
	  <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	    <rng:ref name="model.global"/>
	  </rng:group>
	</rng:choice>
      </rng:zeroOrMore>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.div1</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:ref name="div1"/>
      <rng:zeroOrMore>
	<rng:choice>
	  <rng:ref name="div1"/>
	  <rng:ref name="divGen"/>
	  <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	    <rng:ref name="model.global"/>
	  </rng:group>
	</rng:choice>
      </rng:zeroOrMore>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.main</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of the body element<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">      <!-- this <group> exists just so odd2dtd can put a comma in right place  -->
      <rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	<rng:ref name="macro.bodyPart.pre"/>
      </rng:group>
      <rng:choice>
	<rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	  <rng:ref name="macro.bodyPart.div"/>
	</rng:group>
	<rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	  <rng:ref name="macro.bodyPart.div0"/>
	</rng:group>
	<rng:group>      <!-- this <group> exists just so odd2dtd can get parens in right place  -->
	  <rng:ref name="macro.bodyPart.div1"/>
	</rng:group>
      </rng:choice>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.bodyPart.pre</tei:label>
  <tei:item>groups together a sequence of declarations which are used in
  the definition of macro.bodyPart.main,
  which is itself used in the defintion of the body
  element<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:ref name="divGen"/>
      <rng:zeroOrMore>
        <rng:ref name="model.global"/>
      </rng:zeroOrMore>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.component</tei:label>
  <tei:item>defines the set of component-level elements for use with the mixed
or general base; these are elements which can appear directly within
text bodies or text divisions.
 <tei:input
  ><![CDATA[<rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="model.common"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.drama"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.spoken"/><rng:ref xmlns:rng="http://relaxng.org/ns/structure/1.0" name="mix.dictionaries"/>]]></tei:input></tei:item>
  <tei:label>macro.componentSeq</tei:label>
  <tei:item>defines a sequence of component-level elements (such as paragraphs
or lists) which can occur directly within text divisions and in similar
positions.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
	<rng:group>
	  <rng:ref name="macro.component"/>
	</rng:group>
	<rng:group>
	  <rng:ref name="model.global"/>
	</rng:group>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.fileDescPart</tei:label>
  <tei:item>groups elements which occur inside fileDesc and biblFull<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:ref name="titleStmt"/>
      <rng:optional>
	<rng:ref name="editionStmt"/>
      </rng:optional>
      <rng:optional>
	<rng:ref name="extent"/>
      </rng:optional>
      <rng:ref name="publicationStmt"/>
      <rng:optional>
	<rng:ref name="seriesStmt"/>
      </rng:optional>
      <rng:optional>
	<rng:ref name="notesStmt"/>
      </rng:optional>
    </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.glossSeq</tei:label>
  <tei:item>defines a sequence of descriptive or identifying elements
which characterize a markup object.<tei:input
  ><![CDATA[<rng:group xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:optional><rng:ref name="altIdent"/></rng:optional>
      <rng:zeroOrMore><rng:ref name="equiv"/></rng:zeroOrMore>
      <rng:zeroOrMore><rng:ref name="gloss"/></rng:zeroOrMore>
      <rng:zeroOrMore><rng:ref name="desc"/></rng:zeroOrMore>
     </rng:group>]]></tei:input></tei:item>
  <tei:label>macro.paraContent</tei:label>
  <tei:item>defines the content of paragraphs and similar elements.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
        <rng:text/>
        <rng:ref name="model.gLike"/>
        <rng:ref name="model.phrase"/>
        <rng:ref name="model.inter"/>
        <rng:ref name="model.global"/>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.phraseSeq</tei:label>
  <tei:item>defines a sequence of character data and phrase-level elements.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
<!--      <rng:ref name="macro.phrasegroup"/>-->
    <rng:choice>
     <rng:text/>
     <rng:ref name="model.gLike"/>
     <rng:ref name="model.phrase"/>
     <rng:ref name="model.global"/>
    </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.schemapattern</tei:label>
  <tei:item>A pattern to match elements from the chosen schema language<tei:input
  ><![CDATA[<rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/>]]></tei:input></tei:item>
  <tei:label>macro.specialPara</tei:label>
  <tei:item>defines the content model of elements such as notes or list items,
which either contain a series of component-level elements or else have
the same structure as a paragraph, containing a series of phrase-level
and inter-level elements.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
        <rng:text/>
        <rng:ref name="model.gLike"/>
        <rng:ref name="model.phrase"/>
        <rng:ref name="model.inter"/>
        <rng:ref name="model.divPart"/>
        <rng:ref name="model.global"/>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
  <tei:label>macro.xtext</tei:label>
  <tei:item>defines a sequence of character data and gaiji elements.<tei:input
  ><![CDATA[<rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
      <rng:choice>
	<rng:text/>
	<rng:ref name="model.gLike"/>
      </rng:choice>
    </rng:zeroOrMore>]]></tei:input></tei:item>
</tei:glossList>

`````
