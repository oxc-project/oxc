# externals/tei/Documents/oldODDmanual/index.xml

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1377,10 +1377,9 @@
           In each case, we first need a
           <gi>moduleRef</gi>
           which loads the
 external schema in RELAXNG format:
-          <egXML
-            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<moduleRef
+          <egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<moduleRef
 url="mathml2-main.rng"/> <moduleRef url="svg-main.rng"/>]]></egXML>
           These schemas can be downloaded from
           <ptr target="http://www.w3.org/Math/"/>
           and

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0"?>
<!-- $Date$, $Author$, $Revision$ -->
<TEI
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:xi="http://www.w3.org/2001/XInclude">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI Customisation Handbook</title>
        <author>Sebastian Rahtz</author>
      </titleStmt>
      <publicationStmt>
        <p/>
      </publicationStmt>
      <sourceDesc>
        <p/>
      </sourceDesc>
    </fileDesc>
    <profileDesc/>
  </teiHeader>
  <text>
    <body>
      <div>
        <head>Introduction</head>
        <p>
          This document describes how to produce a customisation of the TEI
P5 schema. From the start, the TEI was intended to be used as a set of
building blocks for creating a schema suitable for a particular
project. This is in keeping with the TEI philosophy of providing a
vocabulary for describing texts, not dictating precisely what those
texts must contain or might have contained. This means that it is
          <emph>likely</emph>
          , not just
          <emph>possible</emph>
          , that you will
want to have a tailored view of the TEI.
        </p>

        <p>
          What do we mean by a
          <soCalled>customisation</soCalled>
          ? It is
important to understand that there is no single DTD or schema which is
the TEI; you always choose from the available modules (there are
currently 22 of them, listed in
          <ptr target="#tab_modlist"/>
          ) those
that you want, with the caveat that the three modules
          <ident>core</ident>
          ,
          <ident>header</ident>
          and
          <ident>textstructure</ident>
          (and
          <ident>tei</ident>
          , when using
RELAXNG) should always be chosen unless you are doing something
seriously arcane (elements in these modules are referred to throughout
the other modules in a promiscuous fashion).
        </p>

        <p>
          There are three ways of customising the TEI:
          <list type="ordered">
            <item>
              Writing a high-level specification for a view of the TEI, and generating
an
              <foreign>ad hoc</foreign>
              DTD or schema; this is the preferred method.
            </item>
            <item>
              Using the DTD modules, and specifying 
in the document DTD subset which features you want activated.
            </item>
            <item>Using the RELAXNG modules, and writing a wrapper schema.</item>
          </list>
          Note that it is not possible at present to use W3C Schema modules
for customization.
        </p>

        <p>
          Although there is no default schema, TEI P5 does provide a number
of example customizations which may very well meet your needs:
          <list type="unordered">
            <item>tei_bare: TEI Absolutely Bare</item>
            <item>teilite: TEI Lite</item>
            <item>tei_corpus: TEI for Linguistic Corpora</item>
            <item>tei_ms: TEI for Manuscript Description</item>
            <item>tei_drama: TEI with Drama</item>
            <item>tei_speech: TEI for Speech Representation</item>
            <item>tei_odds: TEI for authoring ODD</item>
            <item>tei_allPlus: TEI with maximal setup, plus external additions</item>
            <item>tei_svg: TEI with SVG</item>
            <item>tei_math: TEI with MathML</item>
            <item>tei_xinclude: TEI with XInclude (experimental)</item>
            <item>tei_dictionaries: TEI for Dictionaries (experimental)</item>
          </list>
        </p>

        <p>
          Even when you have decided that, for instance, your
application will make use of
          <ident>msdescription</ident>
          and
          <ident>linking</ident>
          modules, you may also want to
          <list type="unordered">
            <item>
              remove elements from some of the modules which you do not expect
to use (it often confuses people editing XML text when they are
offered too big a choice of elements)
            </item>
            <item>
              rename elements (see
              <ptr target="#i18n"/>
              for more discussion of
this)
            </item>
            <item>
              add, delete or change (perhaps to make the datatype stricter)
attributes for existing elements
            </item>
            <item>
              add new elements, and insert them into the TEI class
system
            </item>
          </list>
          We will be seeing examples of each of these in the following sections.
        </p>

        <tei:table
          xmlns:tei="http://www.tei-c.org/ns/1.0"
          xml:base="examples/modules.xml"
          xml:id="tab_modlist"
          rend="rules">
          <tei:head>The TEI modules.</tei:head>
          <tei:row>
            <tei:cell>analysis</tei:cell>
            <tei:cell>Simple analytic mechanisms</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>certainty</tei:cell>
            <tei:cell>Certainty and uncertainty</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>core</tei:hi>
            </tei:cell>
            <tei:cell>Elements common to all TEI documents</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>corpus</tei:cell>
            <tei:cell>Header extensions for corpus texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>declarefs</tei:cell>
            <tei:cell>Feature system declarations</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>dictionaries</tei:cell>
            <tei:cell>Printed dictionaries</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>drama</tei:cell>
            <tei:cell>Performance texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>figures</tei:cell>
            <tei:cell>Tables, formulae, and figures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>gaiji</tei:cell>
            <tei:cell>Character and glyph documentation</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>header</tei:hi>
            </tei:cell>
            <tei:cell>The TEI Header</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>iso-fs</tei:cell>
            <tei:cell>Feature structures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>linking</tei:cell>
            <tei:cell>Linking, segmentation and alignment</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>msdescription</tei:cell>
            <tei:cell>Manuscript Description</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>namesdates</tei:cell>
            <tei:cell>Names and dates</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>nets</tei:cell>
            <tei:cell>Graphs, networks and trees</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>spoken</tei:cell>
            <tei:cell>Transcribed Speech</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>tagdocs</tei:cell>
            <tei:cell>Documentation of TEI modules</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>tei</tei:hi>
            </tei:cell>
            <tei:cell>
              Declarations for datatypes, classes, and macros available to all
TEI modules
            </tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>textcrit</tei:cell>
            <tei:cell>Text criticism</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>textstructure</tei:hi>
            </tei:cell>
            <tei:cell>
              Default
text structure
            </tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>transcr</tei:cell>
            <tei:cell>Transcription of primary sources</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>verse</tei:cell>
            <tei:cell>Verse structures</tei:cell>
          </tei:row>
        </tei:table>
      </div>

      <div>
        <head>Writing ODD specifications</head>

        <p>
          The recommended way to customise the TEI is to create a formal
specification for your needs, as an XML document using TEI markup;
this can compiled into a suitable DTD, RELAXNG schema or W3C Schema,
using the
          <ident type="software">Roma</ident>
          program. This is a web program,
where you can fill in simple forms to say what you want to
do. Advanced users can create the ODD by hand using normal XML editing
tools.
        </p>

        <p>
          If, however, you intend to make extensive use of the TEI in
conjunction with other schemas written in RELAXNG, working directly
with the RELAXNG modules is probably the best skill to learn. Typical
TEI users are more likely to work solely within the confines of the
TEI, and need to use DTDs and W3C Schema as well as RELAXNG, and so
writing customisations in the TEI's own language is usually
better.
        </p>

        <p>
          There are several
important reasons why this high-level method is recommended:
          <list type="ordered">
            <item>It is independent of the schema type (DTD, RELAXNG schema, W3C schema)</item>
            <item>It lets you document your work using the familiar TEI markup.</item>
            <item>It provides full access to the TEI class system.</item>
            <item>
              The
              <ident type="software">Roma</ident>
              utilities generate a single,
portable, schema file which you can transfer to other people without
worrying about link dependencies.
            </item>
          </list>
          The TEI markup used to write the specification is known as ODD
(
          <hi>O</hi>
          ne
          <hi>D</hi>
          ocument
          <hi>D</hi>
          oes it all
          <note place="foot">
            The concepts of ODD were devised and implemented by Lou
Burnard and Michael Sperberg-McQueen early in the development of the
TEI. The language developed over time as the TEI was put together, and
one form of it was documented in the TEI Guidelines (versions 3 and
4); unfortunately, that version of the markup was not what was
actually used to write the TEI Guidelines, which diverged into a more
complex scheme. For version 5 of the TEI, the entire ODD language was
heavily revised and simplified by a working group led by Sebastian
Rahtz, and the Guidelines themselves brought into conformance with
it.
          </note>
          ) An ODD specification is a normal TEI XML document which
makes use of the
          <ident>tagdocs</ident>
          module. This adds a series of
elements which are used to specify a new schema, and modifications to
the TEI element structure. It is described in detail in the TEI
Guidelines chapter
          <title>Documentation Elements</title>
          , so only a
brief summary will be given here.
        </p>

        <p>
          A TEI schema is defined by a
          <gi>schemaSpec</gi>
          element containing an arbitrary mixture of explicit declarations for
objects (i.e. elements, classes, or macro specifications)
and references to other objects containing such declarations. In
simplified form, the data model is
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            schemaSpec = 
  (moduleRef | elementSpec | macroSpec | classSpec )*
          </egXML>
          where
          <gi>elementSpec</gi>
          ,
          <gi>macroSpec</gi>
          and
          <gi>classSpec</gi>
          contain definitions of TEI objects.
          <gi>moduleRef</gi>
          references groups
of existing definitions, in one of two ways:
          <list type="ordered">
            <item>
              If the
              <ident>key</ident>
              attribute is provided, it refers to
the TEI name for a module, and details of that are accessed from the
TEI web service database (which may be a local installation).
            </item>
            <item>
              If the
              <ident>url</ident>
              attribute is provided, it refers to an
external file of schema definitions in the RELAXNG language (this is
used to pull in non-TEI schemas)
            </item>
          </list>
        </p>

        <p>
          In the simplest case, a user-defined schema might simply combine
all the declarations from some nominated modules:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <TEI
              xmlns="http://www.tei-c.org/ns/1.0"
              xml:base="examples/odd1.xml">
              <teiHeader>
                <fileDesc>
                  <titleStmt>
                    <title>TEI with simple setup</title>
                    <author>Sebastian Rahtz</author>
                  </titleStmt>
                  <publicationStmt>
                    <p>freely available</p>
                  </publicationStmt>
                  <sourceDesc>
                    <p>Written from scratch.</p>
                  </sourceDesc>
                </fileDesc>
              </teiHeader>
              <text>
                <body>
                  <schemaSpec
                    ident="oddex1"
                    start="TEI">
                    <moduleRef key="header"/>
                    <moduleRef key="core"/>
                    <moduleRef key="tei"/>
                    <moduleRef key="textstructure"/>
                  </schemaSpec>
                </body>
              </text>
            </TEI>
          </egXML>
          Note that this is a normal TEI document, with a metadata header.
In the other examples that follow, we will usually omit the outer TEI 
wrapper and just show the
          <gi>schemaSpec</gi>
          element.
        </p>

        <p>
          An ODD processor, given such a document, will combine the
declarations which belong to the named modules, and deliver the result
as a schema of some requested type. It might also generate documentation for
all (and only) the elements declared by those modules.
The
          <ident>start</ident>
          attribute of
          <gi>schemaSpec</gi>
          is used to
specify in a RELAXNG schema which elements are valid entry points.
        </p>

        <p>
          You can address individual elements or classes of modules by the
adding
          <gi>elementSpec</gi>
          ,
          <gi>classSpec</gi>
          or
          <gi>macroSpec</gi>
          elements after
          <gi>moduleRef</gi>
          . Each of these must have a
          <ident>mode</ident>
          attribute on it, which can take four values:
          <list type="gloss">
            <label>add</label>
            <item>the object is entirely new.</item>
            <label>replace</label>
            <item>
              the object entirely replaces the existing
object with the same
              <ident>ident</ident>
              .
            </item>
            <label>delete</label>
            <item>
              all references to the original object with the same
              <ident>ident</ident>
              are removed from the schema.
            </item>
            <label>change</label>
            <item>
              child elements of the
object which appear in the original specification are replaced by 
the versions in the new specification. This may be at any level, as we
will see in examples below.
            </item>
          </list>
          It is
an error to provide
          <val>replace</val>
          ,
          <val>delete</val>
          or
          <val>change</val>
          versions for objects which do not already exist
in the TEI, and an error to add something with the same
          <ident>ident</ident>
          attribute as an existing object in the TEI.
        </p>

        <div>
          <head>Adding new elements</head>
          <p>
            A schema can include declarations for new elements, as in
the following example:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xmlns:rng="http://relaxng.org/ns/structure/1.0"
                xml:base="examples/odd1.5.xml"
                ident="oddex1.5"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <elementSpec
                  ident="soundClip"
                  mode="add">
                  <classes>
                    <memberOf key="model.pPart.data"/>
                  </classes>
                  <content>
                    <rng:text/>
                  </content>
                </elementSpec>
              </schemaSpec>
            </egXML>
            A declaration for the element
            <gi>soundClip</gi>
            , which is not defined in the TEI
scheme, will be added to the output schema. This element will also be added to
the existing TEI class
            <ident>model.pPart.data</ident>
            , and will thus be
avilable in TEI conformant documents.
          </p>

          <p>
            In the following example
we add a new element
            <gi>rebirth</gi>
            which is modelled on the existing
            <gi>birth</gi>
            element:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xmlns:rng="http://relaxng.org/ns/structure/1.0"
                xml:base="examples/odd4.xml"
                ident="oddex4"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <moduleRef key="corpus"/>
                <elementSpec
                  ident="rebirth"
                  mode="add">
                  <gloss>Rebirth details</gloss>
                  <desc>
                    contains information about a soul's rebirth, such as its date
    and place.
                  </desc>
                  <classes>
                    <memberOf key="model.persEventLike"/>
                    <memberOf key="att.editLike"/>
                    <memberOf key="att.datable"/>
                    <memberOf key="att.naming"/>
                  </classes>
                  <content>
                    <rng:ref name="macro.phraseSeq"/>
                  </content>
                </elementSpec>
              </schemaSpec>
            </egXML>
            There are usually four parts to such an
element definition:
            <list type="ordered">
              <item>
                An identifier (in this case the value
                <val>rebirth</val>
                for
the
                <ident>ident</ident>
                attribute).
              </item>
              <item>
                Documentation (the
                <gi>gloss</gi>
                and
                <gi>desc</gi>
                elements)
              </item>
              <item>
                Declaration of which classes this element is to be a member of
(
                <ident>att.datable</ident>
                and
                <ident>att.naming</ident>
                ); this is the same as
                <gi>birth</gi>
                ,
which we have to find out by looking at the definition of that
              </item>
              <item>
                The content model for the element, here the general purpose
pattern
                <ident>macro.phraseSeq</ident>
              </item>
            </list>
            There is no need to specify a module for the element to appear in, as
this would not be used for anything.
          </p>
        </div>

        <div>
          <head>Removing elements</head>
          <p>
            Specifing that we do not want some of the elements to appear in
our final schema is easy:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xml:base="examples/odd2.xml"
                ident="oddex2"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <elementSpec
                  ident="headItem"
                  mode="delete"
                  module="core"/>
                <elementSpec
                  ident="headLabel"
                  mode="delete"
                  module="core"/>
                <elementSpec
                  ident="hyphenation"
                  mode="delete"
                  module="header"/>
              </schemaSpec>
            </egXML>
            Note that no child elements of the deleted object are needed, or taken
notice of.
          </p>
        </div>

        <div>
          <head>Changing existing elements</head>

          <p>
            When we come to
            <emph>changing</emph>
            existing elements, the
specification looks a little more complex:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xml:base="examples/odd3.xml"
                ident="oddex3"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <elementSpec
                  ident="div"
                  mode="change">
                  <attList>
                    <attDef
                      ident="type"
                      mode="change"
                      usage="req">
                      <gloss>
                        You must indicate the level of the
	section
                      </gloss>
                      <datatype>
                        <rng:ref
                          xmlns:rng="http://relaxng.org/ns/structure/1.0"
                          name="datatype.Code"/>
                      </datatype>
                      <valList
                        mode="replace"
                        type="closed">
                        <valItem ident="section">
                          <gloss>1st level section</gloss>
                        </valItem>
                        <valItem ident="subsection">
                          <gloss>2nd level section</gloss>
                        </valItem>
                        <valItem ident="subsubsection">
                          <gloss>3rd level section</gloss>
                        </valItem>
                      </valList>
                    </attDef>
                  </attList>
                </elementSpec>
              </schemaSpec>
            </egXML>
            In this example, we are changing the behaviour of the
            <gi>div</gi>
            element so that the
            <ident>type</ident>
            attribute (inherited from the
class
            <ident>att.divLike</ident>
            ) is mandatory and chosen from a fixed
set of values. The
            <val>change</val>
            value for
            <ident>mode</ident>
            must be supplied on each identifiable part of the object which is to
change. So the
            <gi>elementSpec</gi>
            itself is in
            <val>change</val>
            mode, plus the
            <gi>attDef</gi>
            for
            <ident>type</ident>
            , while the
            <gi>valList</gi>
            is in
            <val>replace</val>
            mode. The elements we
have
            <emph>not</emph>
            specified any change for 
(examples, references, etc) are copied from the
original.
          </p>

          <p>
            Change mode can apply to classes as well as elements. In the
following example, we remove a set of attributes which are provided
for any element which is a member of the
            <ident>att.linking</ident>
            class:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xml:base="examples/odd5.xml"
                ident="oddex5"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <moduleRef key="linking"/>
                <classSpec
                  ident="att.global.linking"
                  mode="change"
                  module="linking">
                  <attList>
                    <attDef
                      ident="corresp"
                      mode="delete"/>
                    <attDef
                      ident="synch"
                      mode="delete"/>
                    <attDef
                      ident="sameAs"
                      mode="delete"/>
                    <attDef
                      ident="copyOf"
                      mode="delete"/>
                    <attDef
                      ident="next"
                      mode="delete"/>
                    <attDef
                      ident="prev"
                      mode="delete"/>
                    <attDef
                      ident="exclude"
                      mode="delete"/>
                    <attDef
                      ident="select"
                      mode="delete"/>
                  </attList>
                </classSpec>
              </schemaSpec>
            </egXML>
            If you want to change which elements
            <emph>belong</emph>
            to
            <ident>add.linking</ident>
            , you must change the
            <gi>classes</gi>
            element of each of the elements separately.
          </p>
        </div>

        <div>
          <head>Adding new elements in in a different namespace</head>

          <p>
            A good example of this would be if you wanted to use the W3C XInclude
scheme in your XML. This is a way of referring to external files to be 
transcluded (DTD users will be familiar with the use of file entities
to perform this job). This document, for example, pulls in a 
table (created by an automatic process) by using this piece of code:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<include href="examples/modules.xml" xmlns="http://www.w3.org/2001/XInclude"/>]]></egXML>
            Since the
            <gi>include</gi>
            could occur anywhere, we want to add it to
a TEI class which is referenced almost everywhere;
            <ident>model.inter</ident>
            does this job nicely. We could pull in an
external schema which defines
            <gi>include</gi>
            , but it may be amusing
to define it ourselves using this
            <gi>elementSpec</gi>
            :
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <elementSpec
                xmlns:rng="http://relaxng.org/ns/structure/1.0"
                xml:base="examples/odd6.xml"
                ident="xinclude"
                mode="add"
                ns="http://www.w3.org/2001/XInclude">
                <altIdent>include</altIdent>
                <classes>
                  <memberOf key="model.common"/>
                </classes>
                <content>
                  <rng:optional>
                    <rng:element
                      name="fallback"
                      ns="http://www.w3.org/2001/XInclude">
                      <rng:zeroOrMore>
                        <rng:element>
                          <rng:anyName/>
                          <rng:zeroOrMore>
                            <rng:attribute>
                              <rng:anyName/>
                            </rng:attribute>
                          </rng:zeroOrMore>
                        </rng:element>
                      </rng:zeroOrMore>
                    </rng:element>
                  </rng:optional>
                </content>
                <attList>
                  <attDef
                    ident="href"
                    usage="req">
                    <datatype>
                      <rng:data type="anyURI"/>
                    </datatype>
                  </attDef>
                  <attDef ident="parse">
                    <datatype>
                      <rng:choice>
                        <rng:value>xml</rng:value>
                        <rng:value>text</rng:value>
                      </rng:choice>
                    </datatype>
                    <defaultVal>xml</defaultVal>
                  </attDef>
                  <attDef ident="xpointer">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="encoding">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="accept">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="accept-charset">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="accept-language">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                </attList>
              </elementSpec>
            </egXML>
            Note the new
            <ident>ns</ident>
            attribute on
            <gi>elementSpec</gi>
            which says that this element is not to be defined in the default (TEI)
namespace, and the use of the shorthand RELAXNG method of inline
element definition of
            <gi>fallback</gi>
            within the
            <gi>include</gi>
            element.
          </p>
        </div>

        <div>
          <head>Processing your ODD specification</head>

          <p>
            When you are done customizing, you can turn your ODD into schemas
or DTDs for use with XML editors or validators, or create schema
documentation showing the specification for your elements and
classes. Both of these tasks are the job of the
            <ident type="software">Roma</ident>
            family of software. This consists of a set
of XSLT transformations to manipulate ODD XML files, a script to run
them in the right way (see
            <ptr target="#romacommandline"/>
            ), and a
form-filling web application (see
            <ptr target="#romaweb"/>
            ) to help
you develop the ODD XML and run the transformations.
          </p>
        </div>
      </div>

      <div>
        <head>Working with RELAXNG schema modules</head>
        <p>
          If you want to use the RELAXNG schema modules,
          <note place="foot">
            Examples of RELAXNG in this section are presented
using the compact syntax; when you write TEI customisations in the
ODD system, it is necessary to use the XML syntax.
          </note>
          you must always
write a wrapper schema, selecting the appropriate modules. Thus a minimal TEI
schema might look like this:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI
          </egXML>
          This is clearer than the DTD method, as it loads files
containing definitions from explicit URLs. It is then possible to override
any patterns in the included files; so the following schema
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
[ define [ name = "mentioned" notAllowed [ ] ] ]
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI
          </egXML>
          loads the
          <ident>header</ident>
          module, but then redefines the meaning of
          <gi>mentioned</gi>
          to be the special RELAXNG pattern
          <val>notAllowed</val>
          . This is a powerful and elegant mechanism; the
only downside is that you must understand the inner structure of the
TEI modules.
        </p>
        <p>
          RELAXNG patterns are defined for the TEI as follows:
          <list type="unordered">
            <item>
              Each element, macro and class identifies the module it is part
of; this determines which schema file its definition is written to.
            </item>
            <item>
              Every macro (defined by a
              <gi>macroSpec</gi>
              in the source) has
a RELAXNG pattern of the same name. e.g.
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                macro.glossSeq = altIdent?, equiv*, gloss?, desc?
              </egXML>
              This can be redefined as desired.
            </item>
            <item>
              Class specifications generate a number of patterns, depending on
their type:
              <list type="ordered">
                <item>
                  An attribute class generates a pattern which references
the definition of each of the class attributes.
                </item>
                <item>Each attribute generates a pattern.</item>
                <item>
                  A model class generates a pattern with an initial value of
                  <val>notAllowed</val>
                </item>
              </list>
              Thus the
              <ident>att.timed</ident>
              attribute class generates
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                tei.timed.attributes =
  tei.timed.attribute.start,
  tei.timed.attribute.end,
  tei.timed.attribute.dur
tei.timed.attribute.start =
  attribute start { datatype.uri }?
tei.timed.attribute.end =
  attribute end { datatype.uri }?
tei.timed.attribute.dur =
  attribute dur { xsd:duration }?
              </egXML>
              while the
              <ident>model.listLike</ident>
              model class generates
              <egXML xmlns="http://www.tei-c.org/ns/Examples">model.listLike = notAllowed</egXML>
            </item>
            <item>
              Every element generates at least three patterns; the first
defines the element itself, the second defines its content, and the third its
attributes. For example, the top-level element
              <gi>TEI</gi>
              is defined with:
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                TEI =
  element TEI { TEI.content, TEI.attributes }
TEI.content = tei.teiHeader, tei.teiText
TEI.attributes =
  [ a:defaultValue = "5.0" ] attribute version { xsd:decimal }?,
  [ a:defaultValue = "TEI" ] attribute TEIform { text }?
              </egXML>
              Each of these can be redefined
separately. In addition, for each model class of which the element is
a member, it generates an addition to the class pattern. Thus
              <gi>biblItem</gi>
              is a member of the
              <ident>model.biblLike</ident>
              ,
              <ident>att.declarable</ident>
              , and
              <ident>att.typed</ident>
              classes, so it produces:
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                tei.bibl |= biblItem
tei.declarable |= biblItem
tei.typed |= biblItem
              </egXML>
              so that any reference to
              <code>model.biblLike</code>
              will now allow for
              <gi>biblItem</gi>
              too.
            </item>
          </list>
        </p>
      </div>

      <div>
        <head>Working with the DTD subset</head>
        <p>
          It is also possible to work with DTD modules,
although the TEI does not recommend this any more.
You specify which modules of the TEI you want
to use by means of the DTD internal subset. A minimal TEI
document using this method might start as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<!DOCTYPE TEI SYSTEM "http://www.tei-c.org/release/xml/tei/schema/dtd/tei.dtd" [
<!ENTITY % TEI.header "INCLUDE">
<!ENTITY % TEI.core "INCLUDE">
<!ENTITY % TEI.textstructure "INCLUDE">
]>
<TEI xmlns="http://www.tei-c.org/ns/1.0">]]></egXML>
          This loads the obligatory modules
          <ident>header</ident>
          ,
          <ident>core</ident>
          , and
          <ident>textstructure</ident>
          by setting the
corresponding parameter entity to
          <val>INCLUDE</val>
          .
        </p>

        <p>
          There is a parameter entity for each module(created by prefixing
the module name with
          <code>TEI.</code>
          , so we could request
the
          <ident>linking</ident>
          module to be loaded by adding
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<!ENTITY % TEI.linking "INCLUDE">]]></egXML>
          to the DTD
subset. It is also possible to disable particular elements from the
modules by setting a parameter corresponding to the element. So
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<!ENTITY % ab "IGNORE" >]]></egXML>
          would remove
          <gi>ab</gi>
          from the list of allowed elements. Although this type of
customisation is useful, it is not possible to use the method to add
new elements, change attributes, or manipulate classes. That sort of
change requires a deeper understanding of writing DTD extensions,
beyond the scope of this introduction.
        </p>
      </div>

      <div xml:id="romaweb">
        <head>Roma (web application)</head>
        <p>
          The Roma web application provides a way to specify what you want in
an ODD specification without having to write the XML code. It does
not cover everything which is possible in the ODD language, but should
provide a convenient interface for most tasks.
        </p>

        <p>
          Roma can be initialized with a suggested minimal ODD specification,
or from an existing ODD XML file. This allows you to do some work with
Roma, save the state of the ODD specification, and then reload it for
more changes in a later session.
          <ptr target="#roma_start"/>
          shows
the initial dialogue.
        </p>

        <p>
          The main Roma screen lets you choose
between nine activities:
          <list type="gloss">
            <label>New</label>
            <item>Start a new schema specification.</item>
            <label>Save</label>
            <item>
              Save the current state of the specification
(you will be prompted for a file name to save it as; the suggested
name is taken from the
              <ident>ident</ident>
              attribute of the
              <gi>schemaSpec</gi>
              , which defaults to
              <val>myTei</val>
              .
            </item>
            <label>Customize</label>
            <item>
              As shown in
              <ptr target="#roma_customize"/>
              , this screen lets you specify metadata
about the schema (name, authorship, licensing) and the language in
which you want Roma to operate (for example,
              <ptr target="#roma_in_french"/>
              shows Roma in French).
            </item>
            <label>Modules</label>
            <item>
              Set and maintain the modules which
will be included in the schema;
              <ptr target="#roma_modules"/>
              shows the schema with the standard modules, plus manuscript
description. If you click on a module name, you can edit a list of the
elements which appear in that module (
              <ptr target="#roma_change_module"/>
              ), marking them to be included or
excluded from the schema; clicking in the rightmost link next to each
element lets you edit the attributes for that element.
            </item>
            <label>Add Elements</label>
            <item>
              Create a new element (
              <ptr target="#roma_add_element"/>
              ); note
that when you come to specify the content model of the element, you
can choose to reference any of the existing macros, one of the model
classes,
or construct your own in RELAXNG XML syntax. The TEI classes and
macros are explained in a little more detail in
              <ptr target="#classes"/>
              and
              <ptr target="#macros"/>
              .
You have to create each attribute separately (
              <ptr target="#roma_new_attribute"/>
              ).
            </item>
            <label>Change Classes</label>
            <item>
              List the attribute classes 
(
              <ptr target="#roma_change_class_atts"/>
              ).
If you click on the name of a class, the standard TEI
Guidelines documentation for it is displayed (
              <ptr target="#roma_show_class"/>
              );
clicking the link on the right lets you edit the attributes for that
class (
              <ptr target="#roma_edit_class_atts"/>
              ).
            </item>
            <label>Language</label>
            <item>
              Select the language for automatic
internationalisation (see
              <ptr target="#i18n"/>
              ).
            </item>
            <label>Schema</label>
            <item>
              Create a schema (
              <ptr target="#roma_schema_select"/>
              ); you can choose between Relax NG
(XML syntax), Relax NG (compact syntax), W3C Schema, and DTD.
            </item>
            <label>Documentation</label>
            <item>
              Weave the ODD specification into
documentation in a variety of formats (
              <ptr target="#roma_generate_doc"/>
              ).
            </item>
            <label>Help</label>
            <item>Turn on help for each screen.</item>
          </list>
        </p>

        <figure xml:id="roma_start">
          <head>Roma: opening dialogue</head>
          <graphic
            url="figures/roma_start.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_customize">
          <head>Roma: schema customisation summary</head>
          <graphic
            url="figures/roma_customize.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_modules">
          <head>Roma: selecting modules</head>
          <graphic
            url="figures/roma_modules.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_change_module">
          <head>Roma: changing elements in a module</head>
          <graphic
            url="figures/roma_change_module.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_add_element">
          <head>Roma: adding a new element</head>
          <graphic
            url="figures/roma_add_element.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_show_class">
          <head>Roma: display of class details</head>
          <graphic
            url="figures/roma_show_class.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_change_class_atts">
          <head>Roma: changing attribute classes</head>
          <graphic
            url="figures/roma_change_class_atts.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_edit_class_atts">
          <head>Roma: editing class attributes</head>
          <graphic
            url="figures/roma_edit_class_atts.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_new_attribute">
          <head>Roma: adding a new attribute</head>
          <graphic
            url="figures/roma_new_attribute.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_schema_select">
          <head>Roma: selecting output schema language</head>
          <graphic
            url="figures/roma_schema_select.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_generate_doc">
          <head>Roma: generating documentation (choice of formats)</head>
          <graphic
            url="figures/roma_generate_doc.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_in_french">
          <head>Roma: interface in French</head>
          <graphic
            url="figures/roma_in_french.png"
            width="6in"/>
        </figure>
      </div>

      <div xml:id="romacommandline">
        <head>Roma (command line)</head>
        <p>
          An ODD specification can be processed in a scripting environment
by using the
          <ident type="software">roma</ident>
          command-line script. This takes
the form:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            Usage: roma [options] schemaspec [output_directory]
  options, shown with defaults:
  --xsl=/usr/share/xml/tei/stylesheet
  --teiserver=http://tei.oucs.ox.ac.uk/Query/
  --localsource=  # local copy of P5 sources
  options, binary switches:
  --doc              # create expanded documented ODD (TEI Lite XML)
  --lang=LANG        # language for names of attrbutes and elements
  --doclang=LANG     # language for documentation
  --dochtml          # create HTML version of doc
  --patternprefix=STRING # prefix relax patterns with STRING
  --docpdf           # create PDF version of doc
  --nodtd            # suppress DTD creation
  --norelax          # suppress RELAXNG creation
  --noxsd            # suppress W3C XML Schema creation
  --noteic           # suppress TEI-specific features
  --debug            # leave temporary files, etc.
          </egXML>
          By default the script creates DTD, XSD and RELAXNG schemas, each
of these can be suppressed if needed, and a set of summary
documentation can be created. The
          <ident>xsl</ident>
          and
          <ident>teiserver</ident>
          options point to resources which
          <ident type="software">roma</ident>
          needs to do
its job; if you have a local copy of the TEI XSL stylesheets, or a
local TEI eXist database, you can make the script independent of web access.
        </p>
      </div>

      <div>
        <head>Making use of non-TEI schemas</head>
        <p>
          The TEI was designed to capture all the vagaries of literary and
linguistic
          <emph>text</emph>
          ; it does not attempt to describe other
specialised descriptive languages, such as those for chemistry,
mathematics, and vector graphics, or the technical vocabulary of
fields like law, health care and computer science. Some of the areas
have been addressed as thoroughly as the TEI in their own
standards. But what if we want to write a composite document mixing
material from two fields? Since all the TEI elements are in their own
XML namespace, it is easy to write a document which interleaves TEI
markup with markup from another namespace, as in this example of TEI
and Docbook:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <p
              xmlns="http://www.tei-c.org/ns/1.0"
              xml:base="examples/docbookntei1.xml">
              The button on our web page shows the the date of the manuscript:
              <guibutton xmlns:dbk="http://docbook.org/docbook-ng">
                <date
                  calendar="Julian"
                  value="1732-02-22">
                  Feb. 11, 1731/32, O.S.
                </date>
              </guibutton>
              Note that the representation is as found in the text, not normalized.
            </p>
          </egXML>
          But what about validating this XML against a schema? Using the
Namespace-based Validation Dispatching Language (see
          <ptr target="http://www.nvdl.org/"/>
          ), we can validate the two languages
separately, but we also want
a TEI customisation which checks where insert of
          <soCalled>foreign</soCalled>
          elements is permitted.
This means importing another schema, and changing one or more TEI
classes to allow for the new element(s). If it is also required that 
TEI elements be allowed inside the elements of the other namespace,
we also have to modify the other namespace.
        </p>
        <p>
          Two common cases which do not require interleaving are:
          <list type="ordered">
            <item>
              redefining the content of
              <gi>formula</gi>
              to 
allow for MathML markup.
            </item>
            <item>
              redefining the content of
              <gi>figure</gi>
              to allow SVG
markup.
            </item>
          </list>
          In each case, we first need a
          <gi>moduleRef</gi>
          which loads the
external schema in RELAXNG format:
          <egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<moduleRef
url="mathml2-main.rng"/> <moduleRef url="svg-main.rng"/>]]></egXML>
          These schemas can be downloaded from
          <ptr target="http://www.w3.org/Math/"/>
          and
          <ptr target="http://www.w3.org/TR/SVG11/"/>
          ; note that they may each need a
small fix to remove the RELAXNG
          <gi>start</gi>
          pattern, as this causes
a conflict with the TEI definition. These define respectively two
patterns called
          <val>mathml.math</val>
          and
          <val>svg.svg</val>
          , which we
can proceed to add to TEI content models.
          <list type="unordered">
            <item>
              For MathML, we can redefine an existing macro which
is already provided as a hook inside the content of
              <gi>formula</gi>
              :
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                <macroSpec
                  xmlns:rng="http://relaxng.org/ns/structure/1.0"
                  xml:base="examples/addmath.xml"
                  ident="datatype.Formula"
                  mode="change"
                  type="pe">
                  <content>
                    <rng:ref name="mathml.math"/>
                  </content>
                </macroSpec>
              </egXML>
            </item>
            <item>
              For SVG, we need to change the model of
              <gi>figure</gi>
              , simply
adding a reference to
              <val>svg.svg</val>
              at the end of a
              <gi>choice</gi>
              list:
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                <elementSpec
                  xml:base="examples/addsvg.xml"
                  ident="figure"
                  mode="change">
                  <content>
                    <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
                      <rng:choice>
                        <rng:ref name="model.Incl"/>
                        <rng:ref name="figure"/>
                        <rng:ref name="figDesc"/>
                        <rng:ref name="graphic"/>
                        <rng:ref name="head"/>
                        <rng:ref name="p"/>
                        <rng:ref name="svg.svg"/>
                      </rng:choice>
                    </rng:zeroOrMore>
                  </content>
                </elementSpec>
              </egXML>
            </item>
          </list>
        </p>
      </div>

      <div xml:id="i18n">
        <head>Internationalisation</head>
        <p>
          A common requirement for changing existing elements is
to make the visible names suit a local language.
If we want to use the TEI in an entirely Spanish-speaking
environment, it can be useful to have a copy of the TEI schema
with all the names converted to Spanish. Documents can be created
and edited using this schema, and then translated back to the
canonical form for long-term archiving or distribution.
        </p>

        <p>
          These translations are possible because the TEI
defines names in English for elements and attributes, but does not use
these names directly in content models for other elements. This means
that the names can be changed without breaking the rest of the
system. For example, the content model for
          <gi>series</gi>
          is
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            series.content =
  (text
   | model.gLike
   | title
   | editor
   | respStmt
   | biblScope
   | model.global)*
          </egXML>
          but the
          <q>title</q>
          here refers to the
          <emph>pattern</emph>
          called
          <q>title</q>
          ; this is defined with:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            title =  element title { title.content, title.attributes }
          </egXML>
          If we change it to
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            title =  element titulo { title.content, title.attributes }
          </egXML>
          the definition for
          <gi>series</gi>
          will still work, and the pointers
to the content and attributes of
          <q>title</q>
          remain correct.
        </p>
        <p>
          If we create documents using this schema, how can we be
sure the back translation is easy? Because we can always
go back to the source of the customization to find the original name.
        </p>

        <p>
          The translation process in ODD is simple. Each element or attribute
affected must be supplied in
          <val>change</val>
          mode, with simply
an
          <gi>altIdent</gi>
          provided. For example, here are some translations
into Spanish:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <schemaSpec xml:base="examples/spanish.xml">
              <elementSpec
                ident="quote"
                mode="change"
                module="core">
                <altIdent type="lang">cita</altIdent>
              </elementSpec>
              <elementSpec
                ident="cit"
                mode="change"
                module="core">
                <altIdent type="lang">citaCompl</altIdent>
              </elementSpec>
              <elementSpec
                ident="mentioned"
                mode="change"
                module="core">
                <altIdent type="lang">mencionado</altIdent>
              </elementSpec>
              <elementSpec
                ident="when"
                mode="change"
                module="linking">
                <altIdent type="lang">cuando</altIdent>
                <attList>
                  <attDef
                    ident="unit"
                    mode="change">
                    <altIdent type="lang">unidad</altIdent>
                  </attDef>
                </attList>
              </elementSpec>
            </schemaSpec>
          </egXML>
          Notice that each
          <gi>attDef</gi>
          element must also specify
          <val>change</val>
          mode, as well as the parent
          <gi>elementSpec</gi>
          .
        </p>

        <p>
          Constructing specifications like this by hand is both tedious and
error-prone, and it would be unwise for each separate project to make
its own translations. The TEI Consortium therefore maintains a set of
translated names
          <note place="foot">
            A project initiated by Alejandro
Bia, and extended by Sebastian Rahtz and Arno Mittelbach.
          </note>
          (at
the time of writing, into Spanish, Catalan, French (partial) and
German), and a utility to generate the appropriate ODD code for
elements from all the modules you have selected.  The
          <ident type="software">Roma</ident>
          application automates this to choosing from a drop
down list (
          <ptr target="#roma_lang_select"/>
          ).
          <figure xml:id="roma_lang_select">
            <graphic
              url="figures/roma_lang_select.png"
              width="6in"/>
            <head>
              Choosing language for names in
              <ident>Roma</ident>
            </head>
          </figure>
          The effect of using a translated schema is shown in
          <ptr target="#oxygen_edit_spanish"/>
          ; the
          <ident>oXygen</ident>
          editor is
shown editing
          <title>Hamlet</title>
          with Spanish element and attribute
names.
          <figure xml:id="oxygen_edit_spanish">
            <graphic
              url="figures/oxygen_edit_spanish.png"
              width="6in"/>
            <head>Editing TEI text using a schema translated to Spanish</head>
          </figure>
        </p>
      </div>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version="1.0"?>
<!-- $Date$, $Author$, $Revision$ -->
<TEI
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:xi="http://www.w3.org/2001/XInclude">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI Customisation Handbook</title>
        <author>Sebastian Rahtz</author>
      </titleStmt>
      <publicationStmt>
        <p/>
      </publicationStmt>
      <sourceDesc>
        <p/>
      </sourceDesc>
    </fileDesc>
    <profileDesc/>
  </teiHeader>
  <text>
    <body>
      <div>
        <head>Introduction</head>
        <p>
          This document describes how to produce a customisation of the TEI
P5 schema. From the start, the TEI was intended to be used as a set of
building blocks for creating a schema suitable for a particular
project. This is in keeping with the TEI philosophy of providing a
vocabulary for describing texts, not dictating precisely what those
texts must contain or might have contained. This means that it is
          <emph>likely</emph>
          , not just
          <emph>possible</emph>
          , that you will
want to have a tailored view of the TEI.
        </p>

        <p>
          What do we mean by a
          <soCalled>customisation</soCalled>
          ? It is
important to understand that there is no single DTD or schema which is
the TEI; you always choose from the available modules (there are
currently 22 of them, listed in
          <ptr target="#tab_modlist"/>
          ) those
that you want, with the caveat that the three modules
          <ident>core</ident>
          ,
          <ident>header</ident>
          and
          <ident>textstructure</ident>
          (and
          <ident>tei</ident>
          , when using
RELAXNG) should always be chosen unless you are doing something
seriously arcane (elements in these modules are referred to throughout
the other modules in a promiscuous fashion).
        </p>

        <p>
          There are three ways of customising the TEI:
          <list type="ordered">
            <item>
              Writing a high-level specification for a view of the TEI, and generating
an
              <foreign>ad hoc</foreign>
              DTD or schema; this is the preferred method.
            </item>
            <item>
              Using the DTD modules, and specifying 
in the document DTD subset which features you want activated.
            </item>
            <item>Using the RELAXNG modules, and writing a wrapper schema.</item>
          </list>
          Note that it is not possible at present to use W3C Schema modules
for customization.
        </p>

        <p>
          Although there is no default schema, TEI P5 does provide a number
of example customizations which may very well meet your needs:
          <list type="unordered">
            <item>tei_bare: TEI Absolutely Bare</item>
            <item>teilite: TEI Lite</item>
            <item>tei_corpus: TEI for Linguistic Corpora</item>
            <item>tei_ms: TEI for Manuscript Description</item>
            <item>tei_drama: TEI with Drama</item>
            <item>tei_speech: TEI for Speech Representation</item>
            <item>tei_odds: TEI for authoring ODD</item>
            <item>tei_allPlus: TEI with maximal setup, plus external additions</item>
            <item>tei_svg: TEI with SVG</item>
            <item>tei_math: TEI with MathML</item>
            <item>tei_xinclude: TEI with XInclude (experimental)</item>
            <item>tei_dictionaries: TEI for Dictionaries (experimental)</item>
          </list>
        </p>

        <p>
          Even when you have decided that, for instance, your
application will make use of
          <ident>msdescription</ident>
          and
          <ident>linking</ident>
          modules, you may also want to
          <list type="unordered">
            <item>
              remove elements from some of the modules which you do not expect
to use (it often confuses people editing XML text when they are
offered too big a choice of elements)
            </item>
            <item>
              rename elements (see
              <ptr target="#i18n"/>
              for more discussion of
this)
            </item>
            <item>
              add, delete or change (perhaps to make the datatype stricter)
attributes for existing elements
            </item>
            <item>
              add new elements, and insert them into the TEI class
system
            </item>
          </list>
          We will be seeing examples of each of these in the following sections.
        </p>

        <tei:table
          xmlns:tei="http://www.tei-c.org/ns/1.0"
          xml:base="examples/modules.xml"
          xml:id="tab_modlist"
          rend="rules">
          <tei:head>The TEI modules.</tei:head>
          <tei:row>
            <tei:cell>analysis</tei:cell>
            <tei:cell>Simple analytic mechanisms</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>certainty</tei:cell>
            <tei:cell>Certainty and uncertainty</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>core</tei:hi>
            </tei:cell>
            <tei:cell>Elements common to all TEI documents</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>corpus</tei:cell>
            <tei:cell>Header extensions for corpus texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>declarefs</tei:cell>
            <tei:cell>Feature system declarations</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>dictionaries</tei:cell>
            <tei:cell>Printed dictionaries</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>drama</tei:cell>
            <tei:cell>Performance texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>figures</tei:cell>
            <tei:cell>Tables, formulae, and figures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>gaiji</tei:cell>
            <tei:cell>Character and glyph documentation</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>header</tei:hi>
            </tei:cell>
            <tei:cell>The TEI Header</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>iso-fs</tei:cell>
            <tei:cell>Feature structures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>linking</tei:cell>
            <tei:cell>Linking, segmentation and alignment</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>msdescription</tei:cell>
            <tei:cell>Manuscript Description</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>namesdates</tei:cell>
            <tei:cell>Names and dates</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>nets</tei:cell>
            <tei:cell>Graphs, networks and trees</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>spoken</tei:cell>
            <tei:cell>Transcribed Speech</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>tagdocs</tei:cell>
            <tei:cell>Documentation of TEI modules</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>tei</tei:hi>
            </tei:cell>
            <tei:cell>
              Declarations for datatypes, classes, and macros available to all
TEI modules
            </tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>textcrit</tei:cell>
            <tei:cell>Text criticism</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>textstructure</tei:hi>
            </tei:cell>
            <tei:cell>
              Default
text structure
            </tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>transcr</tei:cell>
            <tei:cell>Transcription of primary sources</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>verse</tei:cell>
            <tei:cell>Verse structures</tei:cell>
          </tei:row>
        </tei:table>
      </div>

      <div>
        <head>Writing ODD specifications</head>

        <p>
          The recommended way to customise the TEI is to create a formal
specification for your needs, as an XML document using TEI markup;
this can compiled into a suitable DTD, RELAXNG schema or W3C Schema,
using the
          <ident type="software">Roma</ident>
          program. This is a web program,
where you can fill in simple forms to say what you want to
do. Advanced users can create the ODD by hand using normal XML editing
tools.
        </p>

        <p>
          If, however, you intend to make extensive use of the TEI in
conjunction with other schemas written in RELAXNG, working directly
with the RELAXNG modules is probably the best skill to learn. Typical
TEI users are more likely to work solely within the confines of the
TEI, and need to use DTDs and W3C Schema as well as RELAXNG, and so
writing customisations in the TEI's own language is usually
better.
        </p>

        <p>
          There are several
important reasons why this high-level method is recommended:
          <list type="ordered">
            <item>It is independent of the schema type (DTD, RELAXNG schema, W3C schema)</item>
            <item>It lets you document your work using the familiar TEI markup.</item>
            <item>It provides full access to the TEI class system.</item>
            <item>
              The
              <ident type="software">Roma</ident>
              utilities generate a single,
portable, schema file which you can transfer to other people without
worrying about link dependencies.
            </item>
          </list>
          The TEI markup used to write the specification is known as ODD
(
          <hi>O</hi>
          ne
          <hi>D</hi>
          ocument
          <hi>D</hi>
          oes it all
          <note place="foot">
            The concepts of ODD were devised and implemented by Lou
Burnard and Michael Sperberg-McQueen early in the development of the
TEI. The language developed over time as the TEI was put together, and
one form of it was documented in the TEI Guidelines (versions 3 and
4); unfortunately, that version of the markup was not what was
actually used to write the TEI Guidelines, which diverged into a more
complex scheme. For version 5 of the TEI, the entire ODD language was
heavily revised and simplified by a working group led by Sebastian
Rahtz, and the Guidelines themselves brought into conformance with
it.
          </note>
          ) An ODD specification is a normal TEI XML document which
makes use of the
          <ident>tagdocs</ident>
          module. This adds a series of
elements which are used to specify a new schema, and modifications to
the TEI element structure. It is described in detail in the TEI
Guidelines chapter
          <title>Documentation Elements</title>
          , so only a
brief summary will be given here.
        </p>

        <p>
          A TEI schema is defined by a
          <gi>schemaSpec</gi>
          element containing an arbitrary mixture of explicit declarations for
objects (i.e. elements, classes, or macro specifications)
and references to other objects containing such declarations. In
simplified form, the data model is
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            schemaSpec = 
  (moduleRef | elementSpec | macroSpec | classSpec )*
          </egXML>
          where
          <gi>elementSpec</gi>
          ,
          <gi>macroSpec</gi>
          and
          <gi>classSpec</gi>
          contain definitions of TEI objects.
          <gi>moduleRef</gi>
          references groups
of existing definitions, in one of two ways:
          <list type="ordered">
            <item>
              If the
              <ident>key</ident>
              attribute is provided, it refers to
the TEI name for a module, and details of that are accessed from the
TEI web service database (which may be a local installation).
            </item>
            <item>
              If the
              <ident>url</ident>
              attribute is provided, it refers to an
external file of schema definitions in the RELAXNG language (this is
used to pull in non-TEI schemas)
            </item>
          </list>
        </p>

        <p>
          In the simplest case, a user-defined schema might simply combine
all the declarations from some nominated modules:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <TEI
              xmlns="http://www.tei-c.org/ns/1.0"
              xml:base="examples/odd1.xml">
              <teiHeader>
                <fileDesc>
                  <titleStmt>
                    <title>TEI with simple setup</title>
                    <author>Sebastian Rahtz</author>
                  </titleStmt>
                  <publicationStmt>
                    <p>freely available</p>
                  </publicationStmt>
                  <sourceDesc>
                    <p>Written from scratch.</p>
                  </sourceDesc>
                </fileDesc>
              </teiHeader>
              <text>
                <body>
                  <schemaSpec
                    ident="oddex1"
                    start="TEI">
                    <moduleRef key="header"/>
                    <moduleRef key="core"/>
                    <moduleRef key="tei"/>
                    <moduleRef key="textstructure"/>
                  </schemaSpec>
                </body>
              </text>
            </TEI>
          </egXML>
          Note that this is a normal TEI document, with a metadata header.
In the other examples that follow, we will usually omit the outer TEI 
wrapper and just show the
          <gi>schemaSpec</gi>
          element.
        </p>

        <p>
          An ODD processor, given such a document, will combine the
declarations which belong to the named modules, and deliver the result
as a schema of some requested type. It might also generate documentation for
all (and only) the elements declared by those modules.
The
          <ident>start</ident>
          attribute of
          <gi>schemaSpec</gi>
          is used to
specify in a RELAXNG schema which elements are valid entry points.
        </p>

        <p>
          You can address individual elements or classes of modules by the
adding
          <gi>elementSpec</gi>
          ,
          <gi>classSpec</gi>
          or
          <gi>macroSpec</gi>
          elements after
          <gi>moduleRef</gi>
          . Each of these must have a
          <ident>mode</ident>
          attribute on it, which can take four values:
          <list type="gloss">
            <label>add</label>
            <item>the object is entirely new.</item>
            <label>replace</label>
            <item>
              the object entirely replaces the existing
object with the same
              <ident>ident</ident>
              .
            </item>
            <label>delete</label>
            <item>
              all references to the original object with the same
              <ident>ident</ident>
              are removed from the schema.
            </item>
            <label>change</label>
            <item>
              child elements of the
object which appear in the original specification are replaced by 
the versions in the new specification. This may be at any level, as we
will see in examples below.
            </item>
          </list>
          It is
an error to provide
          <val>replace</val>
          ,
          <val>delete</val>
          or
          <val>change</val>
          versions for objects which do not already exist
in the TEI, and an error to add something with the same
          <ident>ident</ident>
          attribute as an existing object in the TEI.
        </p>

        <div>
          <head>Adding new elements</head>
          <p>
            A schema can include declarations for new elements, as in
the following example:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xmlns:rng="http://relaxng.org/ns/structure/1.0"
                xml:base="examples/odd1.5.xml"
                ident="oddex1.5"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <elementSpec
                  ident="soundClip"
                  mode="add">
                  <classes>
                    <memberOf key="model.pPart.data"/>
                  </classes>
                  <content>
                    <rng:text/>
                  </content>
                </elementSpec>
              </schemaSpec>
            </egXML>
            A declaration for the element
            <gi>soundClip</gi>
            , which is not defined in the TEI
scheme, will be added to the output schema. This element will also be added to
the existing TEI class
            <ident>model.pPart.data</ident>
            , and will thus be
avilable in TEI conformant documents.
          </p>

          <p>
            In the following example
we add a new element
            <gi>rebirth</gi>
            which is modelled on the existing
            <gi>birth</gi>
            element:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xmlns:rng="http://relaxng.org/ns/structure/1.0"
                xml:base="examples/odd4.xml"
                ident="oddex4"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <moduleRef key="corpus"/>
                <elementSpec
                  ident="rebirth"
                  mode="add">
                  <gloss>Rebirth details</gloss>
                  <desc>
                    contains information about a soul's rebirth, such as its date
    and place.
                  </desc>
                  <classes>
                    <memberOf key="model.persEventLike"/>
                    <memberOf key="att.editLike"/>
                    <memberOf key="att.datable"/>
                    <memberOf key="att.naming"/>
                  </classes>
                  <content>
                    <rng:ref name="macro.phraseSeq"/>
                  </content>
                </elementSpec>
              </schemaSpec>
            </egXML>
            There are usually four parts to such an
element definition:
            <list type="ordered">
              <item>
                An identifier (in this case the value
                <val>rebirth</val>
                for
the
                <ident>ident</ident>
                attribute).
              </item>
              <item>
                Documentation (the
                <gi>gloss</gi>
                and
                <gi>desc</gi>
                elements)
              </item>
              <item>
                Declaration of which classes this element is to be a member of
(
                <ident>att.datable</ident>
                and
                <ident>att.naming</ident>
                ); this is the same as
                <gi>birth</gi>
                ,
which we have to find out by looking at the definition of that
              </item>
              <item>
                The content model for the element, here the general purpose
pattern
                <ident>macro.phraseSeq</ident>
              </item>
            </list>
            There is no need to specify a module for the element to appear in, as
this would not be used for anything.
          </p>
        </div>

        <div>
          <head>Removing elements</head>
          <p>
            Specifing that we do not want some of the elements to appear in
our final schema is easy:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xml:base="examples/odd2.xml"
                ident="oddex2"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <elementSpec
                  ident="headItem"
                  mode="delete"
                  module="core"/>
                <elementSpec
                  ident="headLabel"
                  mode="delete"
                  module="core"/>
                <elementSpec
                  ident="hyphenation"
                  mode="delete"
                  module="header"/>
              </schemaSpec>
            </egXML>
            Note that no child elements of the deleted object are needed, or taken
notice of.
          </p>
        </div>

        <div>
          <head>Changing existing elements</head>

          <p>
            When we come to
            <emph>changing</emph>
            existing elements, the
specification looks a little more complex:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xml:base="examples/odd3.xml"
                ident="oddex3"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <elementSpec
                  ident="div"
                  mode="change">
                  <attList>
                    <attDef
                      ident="type"
                      mode="change"
                      usage="req">
                      <gloss>
                        You must indicate the level of the
	section
                      </gloss>
                      <datatype>
                        <rng:ref
                          xmlns:rng="http://relaxng.org/ns/structure/1.0"
                          name="datatype.Code"/>
                      </datatype>
                      <valList
                        mode="replace"
                        type="closed">
                        <valItem ident="section">
                          <gloss>1st level section</gloss>
                        </valItem>
                        <valItem ident="subsection">
                          <gloss>2nd level section</gloss>
                        </valItem>
                        <valItem ident="subsubsection">
                          <gloss>3rd level section</gloss>
                        </valItem>
                      </valList>
                    </attDef>
                  </attList>
                </elementSpec>
              </schemaSpec>
            </egXML>
            In this example, we are changing the behaviour of the
            <gi>div</gi>
            element so that the
            <ident>type</ident>
            attribute (inherited from the
class
            <ident>att.divLike</ident>
            ) is mandatory and chosen from a fixed
set of values. The
            <val>change</val>
            value for
            <ident>mode</ident>
            must be supplied on each identifiable part of the object which is to
change. So the
            <gi>elementSpec</gi>
            itself is in
            <val>change</val>
            mode, plus the
            <gi>attDef</gi>
            for
            <ident>type</ident>
            , while the
            <gi>valList</gi>
            is in
            <val>replace</val>
            mode. The elements we
have
            <emph>not</emph>
            specified any change for 
(examples, references, etc) are copied from the
original.
          </p>

          <p>
            Change mode can apply to classes as well as elements. In the
following example, we remove a set of attributes which are provided
for any element which is a member of the
            <ident>att.linking</ident>
            class:
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <schemaSpec
                xml:base="examples/odd5.xml"
                ident="oddex5"
                start="TEI">
                <moduleRef key="header"/>
                <moduleRef key="core"/>
                <moduleRef key="tei"/>
                <moduleRef key="textstructure"/>
                <moduleRef key="linking"/>
                <classSpec
                  ident="att.global.linking"
                  mode="change"
                  module="linking">
                  <attList>
                    <attDef
                      ident="corresp"
                      mode="delete"/>
                    <attDef
                      ident="synch"
                      mode="delete"/>
                    <attDef
                      ident="sameAs"
                      mode="delete"/>
                    <attDef
                      ident="copyOf"
                      mode="delete"/>
                    <attDef
                      ident="next"
                      mode="delete"/>
                    <attDef
                      ident="prev"
                      mode="delete"/>
                    <attDef
                      ident="exclude"
                      mode="delete"/>
                    <attDef
                      ident="select"
                      mode="delete"/>
                  </attList>
                </classSpec>
              </schemaSpec>
            </egXML>
            If you want to change which elements
            <emph>belong</emph>
            to
            <ident>add.linking</ident>
            , you must change the
            <gi>classes</gi>
            element of each of the elements separately.
          </p>
        </div>

        <div>
          <head>Adding new elements in in a different namespace</head>

          <p>
            A good example of this would be if you wanted to use the W3C XInclude
scheme in your XML. This is a way of referring to external files to be 
transcluded (DTD users will be familiar with the use of file entities
to perform this job). This document, for example, pulls in a 
table (created by an automatic process) by using this piece of code:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<include href="examples/modules.xml" xmlns="http://www.w3.org/2001/XInclude"/>]]></egXML>
            Since the
            <gi>include</gi>
            could occur anywhere, we want to add it to
a TEI class which is referenced almost everywhere;
            <ident>model.inter</ident>
            does this job nicely. We could pull in an
external schema which defines
            <gi>include</gi>
            , but it may be amusing
to define it ourselves using this
            <gi>elementSpec</gi>
            :
            <egXML xmlns="http://www.tei-c.org/ns/Examples">
              <elementSpec
                xmlns:rng="http://relaxng.org/ns/structure/1.0"
                xml:base="examples/odd6.xml"
                ident="xinclude"
                mode="add"
                ns="http://www.w3.org/2001/XInclude">
                <altIdent>include</altIdent>
                <classes>
                  <memberOf key="model.common"/>
                </classes>
                <content>
                  <rng:optional>
                    <rng:element
                      name="fallback"
                      ns="http://www.w3.org/2001/XInclude">
                      <rng:zeroOrMore>
                        <rng:element>
                          <rng:anyName/>
                          <rng:zeroOrMore>
                            <rng:attribute>
                              <rng:anyName/>
                            </rng:attribute>
                          </rng:zeroOrMore>
                        </rng:element>
                      </rng:zeroOrMore>
                    </rng:element>
                  </rng:optional>
                </content>
                <attList>
                  <attDef
                    ident="href"
                    usage="req">
                    <datatype>
                      <rng:data type="anyURI"/>
                    </datatype>
                  </attDef>
                  <attDef ident="parse">
                    <datatype>
                      <rng:choice>
                        <rng:value>xml</rng:value>
                        <rng:value>text</rng:value>
                      </rng:choice>
                    </datatype>
                    <defaultVal>xml</defaultVal>
                  </attDef>
                  <attDef ident="xpointer">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="encoding">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="accept">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="accept-charset">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                  <attDef ident="accept-language">
                    <datatype>
                      <rng:text/>
                    </datatype>
                  </attDef>
                </attList>
              </elementSpec>
            </egXML>
            Note the new
            <ident>ns</ident>
            attribute on
            <gi>elementSpec</gi>
            which says that this element is not to be defined in the default (TEI)
namespace, and the use of the shorthand RELAXNG method of inline
element definition of
            <gi>fallback</gi>
            within the
            <gi>include</gi>
            element.
          </p>
        </div>

        <div>
          <head>Processing your ODD specification</head>

          <p>
            When you are done customizing, you can turn your ODD into schemas
or DTDs for use with XML editors or validators, or create schema
documentation showing the specification for your elements and
classes. Both of these tasks are the job of the
            <ident type="software">Roma</ident>
            family of software. This consists of a set
of XSLT transformations to manipulate ODD XML files, a script to run
them in the right way (see
            <ptr target="#romacommandline"/>
            ), and a
form-filling web application (see
            <ptr target="#romaweb"/>
            ) to help
you develop the ODD XML and run the transformations.
          </p>
        </div>
      </div>

      <div>
        <head>Working with RELAXNG schema modules</head>
        <p>
          If you want to use the RELAXNG schema modules,
          <note place="foot">
            Examples of RELAXNG in this section are presented
using the compact syntax; when you write TEI customisations in the
ODD system, it is necessary to use the XML syntax.
          </note>
          you must always
write a wrapper schema, selecting the appropriate modules. Thus a minimal TEI
schema might look like this:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI
          </egXML>
          This is clearer than the DTD method, as it loads files
containing definitions from explicit URLs. It is then possible to override
any patterns in the included files; so the following schema
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
[ define [ name = "mentioned" notAllowed [ ] ] ]
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI
          </egXML>
          loads the
          <ident>header</ident>
          module, but then redefines the meaning of
          <gi>mentioned</gi>
          to be the special RELAXNG pattern
          <val>notAllowed</val>
          . This is a powerful and elegant mechanism; the
only downside is that you must understand the inner structure of the
TEI modules.
        </p>
        <p>
          RELAXNG patterns are defined for the TEI as follows:
          <list type="unordered">
            <item>
              Each element, macro and class identifies the module it is part
of; this determines which schema file its definition is written to.
            </item>
            <item>
              Every macro (defined by a
              <gi>macroSpec</gi>
              in the source) has
a RELAXNG pattern of the same name. e.g.
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                macro.glossSeq = altIdent?, equiv*, gloss?, desc?
              </egXML>
              This can be redefined as desired.
            </item>
            <item>
              Class specifications generate a number of patterns, depending on
their type:
              <list type="ordered">
                <item>
                  An attribute class generates a pattern which references
the definition of each of the class attributes.
                </item>
                <item>Each attribute generates a pattern.</item>
                <item>
                  A model class generates a pattern with an initial value of
                  <val>notAllowed</val>
                </item>
              </list>
              Thus the
              <ident>att.timed</ident>
              attribute class generates
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                tei.timed.attributes =
  tei.timed.attribute.start,
  tei.timed.attribute.end,
  tei.timed.attribute.dur
tei.timed.attribute.start =
  attribute start { datatype.uri }?
tei.timed.attribute.end =
  attribute end { datatype.uri }?
tei.timed.attribute.dur =
  attribute dur { xsd:duration }?
              </egXML>
              while the
              <ident>model.listLike</ident>
              model class generates
              <egXML xmlns="http://www.tei-c.org/ns/Examples">model.listLike = notAllowed</egXML>
            </item>
            <item>
              Every element generates at least three patterns; the first
defines the element itself, the second defines its content, and the third its
attributes. For example, the top-level element
              <gi>TEI</gi>
              is defined with:
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                TEI =
  element TEI { TEI.content, TEI.attributes }
TEI.content = tei.teiHeader, tei.teiText
TEI.attributes =
  [ a:defaultValue = "5.0" ] attribute version { xsd:decimal }?,
  [ a:defaultValue = "TEI" ] attribute TEIform { text }?
              </egXML>
              Each of these can be redefined
separately. In addition, for each model class of which the element is
a member, it generates an addition to the class pattern. Thus
              <gi>biblItem</gi>
              is a member of the
              <ident>model.biblLike</ident>
              ,
              <ident>att.declarable</ident>
              , and
              <ident>att.typed</ident>
              classes, so it produces:
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                tei.bibl |= biblItem
tei.declarable |= biblItem
tei.typed |= biblItem
              </egXML>
              so that any reference to
              <code>model.biblLike</code>
              will now allow for
              <gi>biblItem</gi>
              too.
            </item>
          </list>
        </p>
      </div>

      <div>
        <head>Working with the DTD subset</head>
        <p>
          It is also possible to work with DTD modules,
although the TEI does not recommend this any more.
You specify which modules of the TEI you want
to use by means of the DTD internal subset. A minimal TEI
document using this method might start as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<!DOCTYPE TEI SYSTEM "http://www.tei-c.org/release/xml/tei/schema/dtd/tei.dtd" [
<!ENTITY % TEI.header "INCLUDE">
<!ENTITY % TEI.core "INCLUDE">
<!ENTITY % TEI.textstructure "INCLUDE">
]>
<TEI xmlns="http://www.tei-c.org/ns/1.0">]]></egXML>
          This loads the obligatory modules
          <ident>header</ident>
          ,
          <ident>core</ident>
          , and
          <ident>textstructure</ident>
          by setting the
corresponding parameter entity to
          <val>INCLUDE</val>
          .
        </p>

        <p>
          There is a parameter entity for each module(created by prefixing
the module name with
          <code>TEI.</code>
          , so we could request
the
          <ident>linking</ident>
          module to be loaded by adding
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<!ENTITY % TEI.linking "INCLUDE">]]></egXML>
          to the DTD
subset. It is also possible to disable particular elements from the
modules by setting a parameter corresponding to the element. So
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<!ENTITY % ab "IGNORE" >]]></egXML>
          would remove
          <gi>ab</gi>
          from the list of allowed elements. Although this type of
customisation is useful, it is not possible to use the method to add
new elements, change attributes, or manipulate classes. That sort of
change requires a deeper understanding of writing DTD extensions,
beyond the scope of this introduction.
        </p>
      </div>

      <div xml:id="romaweb">
        <head>Roma (web application)</head>
        <p>
          The Roma web application provides a way to specify what you want in
an ODD specification without having to write the XML code. It does
not cover everything which is possible in the ODD language, but should
provide a convenient interface for most tasks.
        </p>

        <p>
          Roma can be initialized with a suggested minimal ODD specification,
or from an existing ODD XML file. This allows you to do some work with
Roma, save the state of the ODD specification, and then reload it for
more changes in a later session.
          <ptr target="#roma_start"/>
          shows
the initial dialogue.
        </p>

        <p>
          The main Roma screen lets you choose
between nine activities:
          <list type="gloss">
            <label>New</label>
            <item>Start a new schema specification.</item>
            <label>Save</label>
            <item>
              Save the current state of the specification
(you will be prompted for a file name to save it as; the suggested
name is taken from the
              <ident>ident</ident>
              attribute of the
              <gi>schemaSpec</gi>
              , which defaults to
              <val>myTei</val>
              .
            </item>
            <label>Customize</label>
            <item>
              As shown in
              <ptr target="#roma_customize"/>
              , this screen lets you specify metadata
about the schema (name, authorship, licensing) and the language in
which you want Roma to operate (for example,
              <ptr target="#roma_in_french"/>
              shows Roma in French).
            </item>
            <label>Modules</label>
            <item>
              Set and maintain the modules which
will be included in the schema;
              <ptr target="#roma_modules"/>
              shows the schema with the standard modules, plus manuscript
description. If you click on a module name, you can edit a list of the
elements which appear in that module (
              <ptr target="#roma_change_module"/>
              ), marking them to be included or
excluded from the schema; clicking in the rightmost link next to each
element lets you edit the attributes for that element.
            </item>
            <label>Add Elements</label>
            <item>
              Create a new element (
              <ptr target="#roma_add_element"/>
              ); note
that when you come to specify the content model of the element, you
can choose to reference any of the existing macros, one of the model
classes,
or construct your own in RELAXNG XML syntax. The TEI classes and
macros are explained in a little more detail in
              <ptr target="#classes"/>
              and
              <ptr target="#macros"/>
              .
You have to create each attribute separately (
              <ptr target="#roma_new_attribute"/>
              ).
            </item>
            <label>Change Classes</label>
            <item>
              List the attribute classes 
(
              <ptr target="#roma_change_class_atts"/>
              ).
If you click on the name of a class, the standard TEI
Guidelines documentation for it is displayed (
              <ptr target="#roma_show_class"/>
              );
clicking the link on the right lets you edit the attributes for that
class (
              <ptr target="#roma_edit_class_atts"/>
              ).
            </item>
            <label>Language</label>
            <item>
              Select the language for automatic
internationalisation (see
              <ptr target="#i18n"/>
              ).
            </item>
            <label>Schema</label>
            <item>
              Create a schema (
              <ptr target="#roma_schema_select"/>
              ); you can choose between Relax NG
(XML syntax), Relax NG (compact syntax), W3C Schema, and DTD.
            </item>
            <label>Documentation</label>
            <item>
              Weave the ODD specification into
documentation in a variety of formats (
              <ptr target="#roma_generate_doc"/>
              ).
            </item>
            <label>Help</label>
            <item>Turn on help for each screen.</item>
          </list>
        </p>

        <figure xml:id="roma_start">
          <head>Roma: opening dialogue</head>
          <graphic
            url="figures/roma_start.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_customize">
          <head>Roma: schema customisation summary</head>
          <graphic
            url="figures/roma_customize.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_modules">
          <head>Roma: selecting modules</head>
          <graphic
            url="figures/roma_modules.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_change_module">
          <head>Roma: changing elements in a module</head>
          <graphic
            url="figures/roma_change_module.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_add_element">
          <head>Roma: adding a new element</head>
          <graphic
            url="figures/roma_add_element.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_show_class">
          <head>Roma: display of class details</head>
          <graphic
            url="figures/roma_show_class.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_change_class_atts">
          <head>Roma: changing attribute classes</head>
          <graphic
            url="figures/roma_change_class_atts.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_edit_class_atts">
          <head>Roma: editing class attributes</head>
          <graphic
            url="figures/roma_edit_class_atts.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_new_attribute">
          <head>Roma: adding a new attribute</head>
          <graphic
            url="figures/roma_new_attribute.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_schema_select">
          <head>Roma: selecting output schema language</head>
          <graphic
            url="figures/roma_schema_select.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_generate_doc">
          <head>Roma: generating documentation (choice of formats)</head>
          <graphic
            url="figures/roma_generate_doc.png"
            width="6in"/>
        </figure>

        <figure xml:id="roma_in_french">
          <head>Roma: interface in French</head>
          <graphic
            url="figures/roma_in_french.png"
            width="6in"/>
        </figure>
      </div>

      <div xml:id="romacommandline">
        <head>Roma (command line)</head>
        <p>
          An ODD specification can be processed in a scripting environment
by using the
          <ident type="software">roma</ident>
          command-line script. This takes
the form:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            Usage: roma [options] schemaspec [output_directory]
  options, shown with defaults:
  --xsl=/usr/share/xml/tei/stylesheet
  --teiserver=http://tei.oucs.ox.ac.uk/Query/
  --localsource=  # local copy of P5 sources
  options, binary switches:
  --doc              # create expanded documented ODD (TEI Lite XML)
  --lang=LANG        # language for names of attrbutes and elements
  --doclang=LANG     # language for documentation
  --dochtml          # create HTML version of doc
  --patternprefix=STRING # prefix relax patterns with STRING
  --docpdf           # create PDF version of doc
  --nodtd            # suppress DTD creation
  --norelax          # suppress RELAXNG creation
  --noxsd            # suppress W3C XML Schema creation
  --noteic           # suppress TEI-specific features
  --debug            # leave temporary files, etc.
          </egXML>
          By default the script creates DTD, XSD and RELAXNG schemas, each
of these can be suppressed if needed, and a set of summary
documentation can be created. The
          <ident>xsl</ident>
          and
          <ident>teiserver</ident>
          options point to resources which
          <ident type="software">roma</ident>
          needs to do
its job; if you have a local copy of the TEI XSL stylesheets, or a
local TEI eXist database, you can make the script independent of web access.
        </p>
      </div>

      <div>
        <head>Making use of non-TEI schemas</head>
        <p>
          The TEI was designed to capture all the vagaries of literary and
linguistic
          <emph>text</emph>
          ; it does not attempt to describe other
specialised descriptive languages, such as those for chemistry,
mathematics, and vector graphics, or the technical vocabulary of
fields like law, health care and computer science. Some of the areas
have been addressed as thoroughly as the TEI in their own
standards. But what if we want to write a composite document mixing
material from two fields? Since all the TEI elements are in their own
XML namespace, it is easy to write a document which interleaves TEI
markup with markup from another namespace, as in this example of TEI
and Docbook:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <p
              xmlns="http://www.tei-c.org/ns/1.0"
              xml:base="examples/docbookntei1.xml">
              The button on our web page shows the the date of the manuscript:
              <guibutton xmlns:dbk="http://docbook.org/docbook-ng">
                <date
                  calendar="Julian"
                  value="1732-02-22">
                  Feb. 11, 1731/32, O.S.
                </date>
              </guibutton>
              Note that the representation is as found in the text, not normalized.
            </p>
          </egXML>
          But what about validating this XML against a schema? Using the
Namespace-based Validation Dispatching Language (see
          <ptr target="http://www.nvdl.org/"/>
          ), we can validate the two languages
separately, but we also want
a TEI customisation which checks where insert of
          <soCalled>foreign</soCalled>
          elements is permitted.
This means importing another schema, and changing one or more TEI
classes to allow for the new element(s). If it is also required that 
TEI elements be allowed inside the elements of the other namespace,
we also have to modify the other namespace.
        </p>
        <p>
          Two common cases which do not require interleaving are:
          <list type="ordered">
            <item>
              redefining the content of
              <gi>formula</gi>
              to 
allow for MathML markup.
            </item>
            <item>
              redefining the content of
              <gi>figure</gi>
              to allow SVG
markup.
            </item>
          </list>
          In each case, we first need a
          <gi>moduleRef</gi>
          which loads the
external schema in RELAXNG format:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[<moduleRef
url="mathml2-main.rng"/> <moduleRef url="svg-main.rng"/>]]></egXML>
          These schemas can be downloaded from
          <ptr target="http://www.w3.org/Math/"/>
          and
          <ptr target="http://www.w3.org/TR/SVG11/"/>
          ; note that they may each need a
small fix to remove the RELAXNG
          <gi>start</gi>
          pattern, as this causes
a conflict with the TEI definition. These define respectively two
patterns called
          <val>mathml.math</val>
          and
          <val>svg.svg</val>
          , which we
can proceed to add to TEI content models.
          <list type="unordered">
            <item>
              For MathML, we can redefine an existing macro which
is already provided as a hook inside the content of
              <gi>formula</gi>
              :
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                <macroSpec
                  xmlns:rng="http://relaxng.org/ns/structure/1.0"
                  xml:base="examples/addmath.xml"
                  ident="datatype.Formula"
                  mode="change"
                  type="pe">
                  <content>
                    <rng:ref name="mathml.math"/>
                  </content>
                </macroSpec>
              </egXML>
            </item>
            <item>
              For SVG, we need to change the model of
              <gi>figure</gi>
              , simply
adding a reference to
              <val>svg.svg</val>
              at the end of a
              <gi>choice</gi>
              list:
              <egXML xmlns="http://www.tei-c.org/ns/Examples">
                <elementSpec
                  xml:base="examples/addsvg.xml"
                  ident="figure"
                  mode="change">
                  <content>
                    <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
                      <rng:choice>
                        <rng:ref name="model.Incl"/>
                        <rng:ref name="figure"/>
                        <rng:ref name="figDesc"/>
                        <rng:ref name="graphic"/>
                        <rng:ref name="head"/>
                        <rng:ref name="p"/>
                        <rng:ref name="svg.svg"/>
                      </rng:choice>
                    </rng:zeroOrMore>
                  </content>
                </elementSpec>
              </egXML>
            </item>
          </list>
        </p>
      </div>

      <div xml:id="i18n">
        <head>Internationalisation</head>
        <p>
          A common requirement for changing existing elements is
to make the visible names suit a local language.
If we want to use the TEI in an entirely Spanish-speaking
environment, it can be useful to have a copy of the TEI schema
with all the names converted to Spanish. Documents can be created
and edited using this schema, and then translated back to the
canonical form for long-term archiving or distribution.
        </p>

        <p>
          These translations are possible because the TEI
defines names in English for elements and attributes, but does not use
these names directly in content models for other elements. This means
that the names can be changed without breaking the rest of the
system. For example, the content model for
          <gi>series</gi>
          is
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            series.content =
  (text
   | model.gLike
   | title
   | editor
   | respStmt
   | biblScope
   | model.global)*
          </egXML>
          but the
          <q>title</q>
          here refers to the
          <emph>pattern</emph>
          called
          <q>title</q>
          ; this is defined with:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            title =  element title { title.content, title.attributes }
          </egXML>
          If we change it to
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            title =  element titulo { title.content, title.attributes }
          </egXML>
          the definition for
          <gi>series</gi>
          will still work, and the pointers
to the content and attributes of
          <q>title</q>
          remain correct.
        </p>
        <p>
          If we create documents using this schema, how can we be
sure the back translation is easy? Because we can always
go back to the source of the customization to find the original name.
        </p>

        <p>
          The translation process in ODD is simple. Each element or attribute
affected must be supplied in
          <val>change</val>
          mode, with simply
an
          <gi>altIdent</gi>
          provided. For example, here are some translations
into Spanish:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <schemaSpec xml:base="examples/spanish.xml">
              <elementSpec
                ident="quote"
                mode="change"
                module="core">
                <altIdent type="lang">cita</altIdent>
              </elementSpec>
              <elementSpec
                ident="cit"
                mode="change"
                module="core">
                <altIdent type="lang">citaCompl</altIdent>
              </elementSpec>
              <elementSpec
                ident="mentioned"
                mode="change"
                module="core">
                <altIdent type="lang">mencionado</altIdent>
              </elementSpec>
              <elementSpec
                ident="when"
                mode="change"
                module="linking">
                <altIdent type="lang">cuando</altIdent>
                <attList>
                  <attDef
                    ident="unit"
                    mode="change">
                    <altIdent type="lang">unidad</altIdent>
                  </attDef>
                </attList>
              </elementSpec>
            </schemaSpec>
          </egXML>
          Notice that each
          <gi>attDef</gi>
          element must also specify
          <val>change</val>
          mode, as well as the parent
          <gi>elementSpec</gi>
          .
        </p>

        <p>
          Constructing specifications like this by hand is both tedious and
error-prone, and it would be unwise for each separate project to make
its own translations. The TEI Consortium therefore maintains a set of
translated names
          <note place="foot">
            A project initiated by Alejandro
Bia, and extended by Sebastian Rahtz and Arno Mittelbach.
          </note>
          (at
the time of writing, into Spanish, Catalan, French (partial) and
German), and a utility to generate the appropriate ODD code for
elements from all the modules you have selected.  The
          <ident type="software">Roma</ident>
          application automates this to choosing from a drop
down list (
          <ptr target="#roma_lang_select"/>
          ).
          <figure xml:id="roma_lang_select">
            <graphic
              url="figures/roma_lang_select.png"
              width="6in"/>
            <head>
              Choosing language for names in
              <ident>Roma</ident>
            </head>
          </figure>
          The effect of using a translated schema is shown in
          <ptr target="#oxygen_edit_spanish"/>
          ; the
          <ident>oXygen</ident>
          editor is
shown editing
          <title>Hamlet</title>
          with Spanish element and attribute
names.
          <figure xml:id="oxygen_edit_spanish">
            <graphic
              url="figures/oxygen_edit_spanish.png"
              width="6in"/>
            <head>Editing TEI text using a schema translated to Spanish</head>
          </figure>
        </p>
      </div>
    </body>
  </text>
</TEI>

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
@@ -955,11 +955,9 @@
           <item>redefining the content of <gi>figure</gi> to allow SVG
 markup.</item>
         </list>
 In each case, we first need a <gi>moduleRef</gi> which loads the
-external schema in RELAXNG format: <egXML
-          xmlns='http://www.tei-c.org/ns/Examples'
-        ><![CDATA[<moduleRef
+external schema in RELAXNG format: <egXML xmlns='http://www.tei-c.org/ns/Examples'><![CDATA[<moduleRef
 url="mathml2-main.rng"/> <moduleRef url="svg-main.rng"/>]]></egXML>
 These schemas can be downloaded from <ptr target='http://www.w3.org/Math/' /> and <ptr
           target='http://www.w3.org/TR/SVG11/'
         />; note that they may each need a

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' ?>
<!-- $Date$, $Author$, $Revision$ -->
<TEI xmlns:xi='http://www.w3.org/2001/XInclude' xmlns='http://www.tei-c.org/ns/1.0'>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI Customisation Handbook</title>
        <author>Sebastian Rahtz</author>
      </titleStmt>
      <publicationStmt>
        <p />
      </publicationStmt>
      <sourceDesc>
        <p />
      </sourceDesc>
    </fileDesc>
    <profileDesc />
  </teiHeader>
  <text>
    <body>
      <div>
        <head>Introduction</head>
        <p>This document describes how to produce a customisation of the TEI
P5 schema. From the start, the TEI was intended to be used as a set of
building blocks for creating a schema suitable for a particular
project. This is in keeping with the TEI philosophy of providing a
vocabulary for describing texts, not dictating precisely what those
texts must contain or might have contained. This means that it is
<emph>likely</emph>, not just <emph>possible</emph>, that you will
want to have a tailored view of the TEI.</p>

        <p>What do we mean by a <soCalled>customisation</soCalled>? It is
important to understand that there is no single DTD or schema which is
the TEI; you always choose from the available modules (there are
currently 22 of them, listed in <ptr target='#tab_modlist' />) those
that you want, with the caveat that the three modules
<ident>core</ident>, <ident>header</ident> and
<ident>textstructure</ident> (and <ident>tei</ident>, when using
RELAXNG) should always be chosen unless you are doing something
seriously arcane (elements in these modules are referred to throughout
the other modules in a promiscuous fashion). </p>

        <p>There are three ways of customising the TEI:
<list type='ordered'>
          <item>Writing a high-level specification for a view of the TEI, and generating
an <foreign>ad hoc</foreign> DTD or schema; this is the preferred method.
</item>
          <item>Using the DTD modules, and specifying 
in the document DTD subset which features you want activated. </item>
          <item>Using the RELAXNG modules, and writing a wrapper schema.</item>
        </list>
Note that it is not possible at present to use W3C Schema modules
for customization.</p>

        <p>Although there is no default schema, TEI P5 does provide a number
of example customizations which may very well meet your needs:
<list type='unordered'>
          <item>tei_bare: TEI Absolutely Bare</item>
          <item>teilite: TEI Lite</item>
          <item>tei_corpus: TEI for Linguistic Corpora</item>
          <item>tei_ms: TEI for Manuscript Description</item>
          <item>tei_drama: TEI with Drama</item>
          <item>tei_speech: TEI for Speech Representation</item>
          <item>tei_odds: TEI for authoring ODD</item>
          <item>tei_allPlus: TEI with maximal setup, plus external additions</item>
          <item>tei_svg: TEI with SVG</item>
          <item>tei_math: TEI with MathML</item>
          <item>tei_xinclude: TEI with XInclude (experimental)</item>
          <item>tei_dictionaries: TEI for Dictionaries (experimental)</item>
        </list>
</p>

        <p>Even when you have decided that, for instance, your
application will make use of <ident>msdescription</ident> and
<ident>linking</ident> modules, you may also want to
<list type='unordered'>
          <item>remove elements from some of the modules which you do not expect
to use (it often confuses people editing XML text when they are
offered too big a choice of elements)</item>
          <item>rename elements (see <ptr target='#i18n' /> for more discussion of
this)</item>
          <item>add, delete or change (perhaps to make the datatype stricter)
attributes for existing elements
</item>
          <item>add new elements, and insert them into the TEI class
system</item>
        </list>
We will be seeing examples of each of these in the following sections.</p>

        <tei:table
          xmlns:tei='http://www.tei-c.org/ns/1.0'
          rend='rules'
          xml:id='tab_modlist'
          xml:base='examples/modules.xml'
        >
          <tei:head>The TEI modules.</tei:head>
          <tei:row>
            <tei:cell>analysis</tei:cell>
            <tei:cell>Simple analytic mechanisms</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>certainty</tei:cell>
            <tei:cell>Certainty and uncertainty</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>core</tei:hi>
            </tei:cell>
            <tei:cell>Elements common to all TEI documents</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>corpus</tei:cell>
            <tei:cell>Header extensions for corpus texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>declarefs</tei:cell>
            <tei:cell>Feature system declarations</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>dictionaries</tei:cell>
            <tei:cell>Printed dictionaries</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>drama</tei:cell>
            <tei:cell>Performance texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>figures</tei:cell>
            <tei:cell>Tables, formulae, and figures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>gaiji</tei:cell>
            <tei:cell>Character and glyph documentation</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>header</tei:hi>
            </tei:cell>
            <tei:cell>The TEI Header</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>iso-fs</tei:cell>
            <tei:cell>Feature structures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>linking</tei:cell>
            <tei:cell>Linking, segmentation and alignment</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>msdescription</tei:cell>
            <tei:cell>Manuscript Description</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>namesdates</tei:cell>
            <tei:cell>Names and dates</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>nets</tei:cell>
            <tei:cell>Graphs, networks and trees</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>spoken</tei:cell>
            <tei:cell>Transcribed Speech</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>tagdocs</tei:cell>
            <tei:cell>Documentation of TEI modules</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>tei</tei:hi>
            </tei:cell>
            <tei:cell>Declarations for datatypes, classes, and macros available to all
TEI modules</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>textcrit</tei:cell>
            <tei:cell>Text criticism</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>textstructure</tei:hi>
            </tei:cell>
            <tei:cell>Default
text structure</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>transcr</tei:cell>
            <tei:cell>Transcription of primary sources</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>verse</tei:cell>
            <tei:cell>Verse structures</tei:cell>
          </tei:row>
        </tei:table>
      </div>

      <div>
        <head>Writing ODD specifications</head>

        <p>The recommended way to customise the TEI is to create a formal
specification for your needs, as an XML document using TEI markup;
this can compiled into a suitable DTD, RELAXNG schema or W3C Schema,
using the <ident type='software'>Roma</ident> program. This is a web program,
where you can fill in simple forms to say what you want to
do. Advanced users can create the ODD by hand using normal XML editing
tools.</p>

        <p>If, however, you intend to make extensive use of the TEI in
conjunction with other schemas written in RELAXNG, working directly
with the RELAXNG modules is probably the best skill to learn. Typical
TEI users are more likely to work solely within the confines of the
TEI, and need to use DTDs and W3C Schema as well as RELAXNG, and so
writing customisations in the TEI's own language is usually
better.</p>

        <p>There are several
important reasons why this high-level method is recommended:
<list type='ordered'>
          <item>It is independent of the schema type (DTD, RELAXNG schema, W3C schema)</item>
          <item>It lets you document your work using the familiar TEI markup.</item>
          <item>It provides full access to the TEI class system.</item>
          <item>The <ident type='software'>Roma</ident> utilities generate a single,
portable, schema file which you can transfer to other people without
worrying about link dependencies.</item>
        </list>
The TEI markup used to write the specification is known as ODD
(<hi>O</hi>ne <hi>D</hi>ocument <hi>D</hi>oes it all<note
          place='foot'
        >The concepts of ODD were devised and implemented by Lou
Burnard and Michael Sperberg-McQueen early in the development of the
TEI. The language developed over time as the TEI was put together, and
one form of it was documented in the TEI Guidelines (versions 3 and
4); unfortunately, that version of the markup was not what was
actually used to write the TEI Guidelines, which diverged into a more
complex scheme. For version 5 of the TEI, the entire ODD language was
heavily revised and simplified by a working group led by Sebastian
Rahtz, and the Guidelines themselves brought into conformance with
it.</note>) An ODD specification is a normal TEI XML document which
makes use of the <ident>tagdocs</ident> module. This adds a series of
elements which are used to specify a new schema, and modifications to
the TEI element structure. It is described in detail in the TEI
Guidelines chapter <title>Documentation Elements</title>, so only a
brief summary will be given here.</p>

        <p>A TEI schema is defined by a <gi>schemaSpec</gi>
element containing an arbitrary mixture of explicit declarations for
objects (i.e. elements, classes, or macro specifications)
and references to other objects containing such declarations. In
simplified form, the data model is
<egXML xmlns='http://www.tei-c.org/ns/Examples'>schemaSpec = 
  (moduleRef | elementSpec | macroSpec | classSpec )*</egXML>
where <gi>elementSpec</gi>, <gi>macroSpec</gi> and  <gi>classSpec</gi>
contain definitions of TEI objects. <gi>moduleRef</gi> references groups
of existing definitions, in one of two ways:
<list type='ordered'>
          <item>If the <ident>key</ident> attribute is provided, it refers to
the TEI name for a module, and details of that are accessed from the
TEI web service database (which may be a local installation).</item>
          <item>If the <ident>url</ident> attribute is provided, it refers to an
external file of schema definitions in the RELAXNG language (this is
used to pull in non-TEI schemas)</item>
        </list>
</p>

        <p>In the simplest case, a user-defined schema might simply combine
all the declarations from some nominated modules:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <TEI xmlns='http://www.tei-c.org/ns/1.0' xml:base='examples/odd1.xml'>
            <teiHeader>
              <fileDesc>
                <titleStmt>
                  <title>TEI with simple setup</title>
                  <author>Sebastian Rahtz</author>
                </titleStmt>
                <publicationStmt>
                  <p>freely available</p>
                </publicationStmt>
                <sourceDesc>
                  <p>Written from scratch.</p>
                </sourceDesc>
              </fileDesc>
            </teiHeader>
            <text>
              <body>
                <schemaSpec ident='oddex1' start='TEI'>
                  <moduleRef key='header' />
                  <moduleRef key='core' />
                  <moduleRef key='tei' />
                  <moduleRef key='textstructure' />
                </schemaSpec>
              </body>
            </text>
          </TEI>
        </egXML>
Note that this is a normal TEI document, with a metadata header.
In the other examples that follow, we will usually omit the outer TEI 
wrapper and just show the <gi>schemaSpec</gi> element.</p>

        <p>An ODD processor, given such a document, will combine the
declarations which belong to the named modules, and deliver the result
as a schema of some requested type. It might also generate documentation for
all (and only) the elements declared by those modules.
The <ident>start</ident> attribute of <gi>schemaSpec</gi> is used to
specify in a RELAXNG schema which elements are valid entry points.</p>

        <p>You can address individual elements or classes of modules by the
adding <gi>elementSpec</gi>, <gi>classSpec</gi> or <gi>macroSpec</gi>
elements after <gi>moduleRef</gi>. Each of these must have a
<ident>mode</ident> attribute on it, which can take four values:
<list type='gloss'>
          <label>add</label>
          <item>the object is entirely new. </item>
          <label>replace</label>
          <item>the object entirely replaces the existing
object with the same <ident>ident</ident>.</item>
          <label>delete</label>
          <item>all references to the  original object with the same 
<ident>ident</ident> are removed from the schema.</item>
          <label>change</label>
          <item>child elements of the
object which appear in the original specification are replaced by 
the versions in the new specification. This may be at any level, as we
will see in examples below.</item>
        </list>
It is
an error to provide <val>replace</val>, <val>delete</val> or
<val>change</val> versions for objects which do not already exist
in the TEI, and an error to add something with the same
<ident>ident</ident> attribute as an existing object in the TEI.</p>

        <div>
          <head>Adding new elements</head>
          <p>A schema can include declarations for new elements, as in
the following example:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              ident='oddex1.5'
              start='TEI'
              xml:base='examples/odd1.5.xml'
            >
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <elementSpec ident='soundClip' mode='add'>
                <classes>
                  <memberOf key='model.pPart.data' />
                </classes>
                <content>
                  <rng:text />
                </content>
              </elementSpec>
            </schemaSpec>
          </egXML>
A declaration for the element <gi>soundClip</gi>, which is not defined in the TEI
scheme, will be added to the output schema. This element will also be added to
the existing TEI class <ident>model.pPart.data</ident>, and will thus be
avilable in TEI conformant documents.</p>

          <p>In the following example
we add a new element <gi>rebirth</gi> which is modelled on the existing
<gi>birth</gi> element:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              ident='oddex4'
              start='TEI'
              xml:base='examples/odd4.xml'
            >
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <moduleRef key='corpus' />
              <elementSpec ident='rebirth' mode='add'>
                <gloss>Rebirth details</gloss>
                <desc>contains information about a soul's rebirth, such as its date
    and place.</desc>
                <classes>
                  <memberOf key='model.persEventLike' />
                  <memberOf key='att.editLike' />
                  <memberOf key='att.datable' />
                  <memberOf key='att.naming' />
                </classes>
                <content>
                  <rng:ref name='macro.phraseSeq' />
                </content>
              </elementSpec>
            </schemaSpec>
          </egXML>
There are usually four parts to such an
element definition:
<list type='ordered'>
            <item>An identifier (in this case the value <val>rebirth</val> for
the <ident>ident</ident> attribute).</item>
            <item>Documentation (the <gi>gloss</gi> and <gi>desc</gi>
elements)</item>
            <item>Declaration of which classes this element is to be a member of
(<ident>att.datable</ident>
and <ident>att.naming</ident>); this is the same as <gi>birth</gi>,
which we have to find out by looking at the definition of that </item>
            <item>The content model for the element, here the general purpose
pattern <ident>macro.phraseSeq</ident></item>
          </list>
There is no need to specify a module for the element to appear in, as
this would not be used for anything.</p>
        </div>

        <div>
          <head>Removing elements</head>
          <p>Specifing that we do not want  some of the elements to appear in
our final schema is easy:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec ident='oddex2' start='TEI' xml:base='examples/odd2.xml'>
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <elementSpec ident='headItem' mode='delete' module='core' />
              <elementSpec ident='headLabel' mode='delete' module='core' />
              <elementSpec ident='hyphenation' mode='delete' module='header' />
            </schemaSpec>
          </egXML>
Note that no child elements of the deleted object are needed, or  taken
notice of. </p>
        </div>

        <div>
          <head>Changing existing elements</head>

          <p>When we come to <emph>changing</emph> existing elements, the
specification looks a little more complex:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec ident='oddex3' start='TEI' xml:base='examples/odd3.xml'>
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <elementSpec ident='div' mode='change'>
                <attList>
                  <attDef ident='type' usage='req' mode='change'>
                    <gloss>You must indicate the level of the
	section</gloss>
                    <datatype>
                      <rng:ref xmlns:rng='http://relaxng.org/ns/structure/1.0' name='datatype.Code' />
                    </datatype>
                    <valList type='closed' mode='replace'>
                      <valItem ident='section'>
                        <gloss>1st level section</gloss>
                      </valItem>
                      <valItem ident='subsection'>
                        <gloss>2nd level section</gloss>
                      </valItem>
                      <valItem ident='subsubsection'>
                        <gloss>3rd level section</gloss>
                      </valItem>
                    </valList>
                  </attDef>
                </attList>
              </elementSpec>
            </schemaSpec>
          </egXML>
In this example, we are changing the behaviour of the <gi>div</gi>
element so that the <ident>type</ident> attribute (inherited from the
class <ident>att.divLike</ident>) is mandatory and chosen from a fixed
set of values. The <val>change</val> value for <ident>mode</ident>
must be supplied on each identifiable part of the object which is to
change. So the <gi>elementSpec</gi> itself is in <val>change</val>
mode, plus the <gi>attDef</gi> for <ident>type</ident>, while the
<gi>valList</gi> is in <val>replace</val> mode. The elements we
have <emph>not</emph> specified any change for 
(examples, references, etc) are copied from the
original.</p>

          <p>Change mode can apply to classes as well as elements. In the
following example, we remove a set of attributes which are provided
for any element which is a member of the <ident>att.linking</ident> class:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec ident='oddex5' start='TEI' xml:base='examples/odd5.xml'>
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <moduleRef key='linking' />
              <classSpec module='linking' ident='att.global.linking' mode='change'>
                <attList>
                  <attDef ident='corresp' mode='delete' />
                  <attDef ident='synch' mode='delete' />
                  <attDef ident='sameAs' mode='delete' />
                  <attDef ident='copyOf' mode='delete' />
                  <attDef ident='next' mode='delete' />
                  <attDef ident='prev' mode='delete' />
                  <attDef ident='exclude' mode='delete' />
                  <attDef ident='select' mode='delete' />
                </attList>
              </classSpec>
            </schemaSpec>
          </egXML>
If you want to change which elements <emph>belong</emph> to 
<ident>add.linking</ident>, you must change the <gi>classes</gi>
element of each of the elements separately.</p>
        </div>

        <div>
          <head>Adding new elements in in a different namespace</head>

          <p>A good example of this would be if you wanted to use the W3C XInclude
scheme in your XML. This is a way of referring to  external files to be 
transcluded (DTD users will be familiar with the use of file entities
to perform this job). This document, for example, pulls in a 
table (created by an automatic process) by using this piece of code:
<egXML
            xmlns='http://www.tei-c.org/ns/Examples'
          ><![CDATA[<include href="examples/modules.xml" xmlns="http://www.w3.org/2001/XInclude"/>]]></egXML>
Since the <gi>include</gi> could occur anywhere, we want to add it to
a TEI class which is referenced almost everywhere;
<ident>model.inter</ident> does this job nicely. We could pull in an
external schema which defines <gi>include</gi>, but it may be amusing
to define it ourselves using this <gi>elementSpec</gi>:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <elementSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              ident='xinclude'
              mode='add'
              ns='http://www.w3.org/2001/XInclude'
              xml:base='examples/odd6.xml'
            >
              <altIdent>include</altIdent>
              <classes>
                <memberOf key='model.common' />
              </classes>
              <content>
                <rng:optional>
                  <rng:element name='fallback' ns='http://www.w3.org/2001/XInclude'>
                    <rng:zeroOrMore>
                      <rng:element>
                        <rng:anyName />
                        <rng:zeroOrMore>
                          <rng:attribute>
                            <rng:anyName />
                          </rng:attribute>
                        </rng:zeroOrMore>
                      </rng:element>
                    </rng:zeroOrMore>
                  </rng:element>
                </rng:optional>
              </content>
              <attList>
                <attDef ident='href' usage='req'>
                  <datatype>
                    <rng:data type='anyURI' />
                  </datatype>
                </attDef>
                <attDef ident='parse'>
                  <datatype>
                    <rng:choice>
                      <rng:value>xml</rng:value>
                      <rng:value>text</rng:value>
                    </rng:choice>
                  </datatype>
                  <defaultVal>xml</defaultVal>
                </attDef>
                <attDef ident='xpointer'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='encoding'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='accept'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='accept-charset'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='accept-language'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
              </attList>
            </elementSpec>
          </egXML>
Note the new <ident>ns</ident> attribute on <gi>elementSpec</gi> 
which says that this element is not to be defined in the default (TEI)
namespace, and the use of the shorthand RELAXNG method of inline
element definition of <gi>fallback</gi> within the <gi>include</gi>
element. </p>
        </div>

        <div>
          <head>Processing your ODD specification</head>

          <p>When you are done customizing, you can turn your ODD into schemas
or DTDs for use with XML editors or validators, or create schema
documentation showing the specification for your elements and
classes. Both of these tasks are the job of the
<ident type='software'>Roma</ident> family of software. This consists of a set
of XSLT transformations to manipulate ODD XML files, a script to run
them in the right way (see <ptr target='#romacommandline' />), and a
form-filling web application (see <ptr target='#romaweb' />) to help
you develop the ODD XML and run the transformations.</p>
        </div>
      </div>

      <div>
        <head>Working with RELAXNG schema modules</head>
        <p>If you want to use the RELAXNG schema modules,<note
          place='foot'
        >Examples of RELAXNG in this section are presented
using the compact syntax; when you write TEI customisations in the
ODD system, it is necessary to use the XML syntax.</note> you must always
write a wrapper schema, selecting the appropriate modules. Thus a minimal TEI
schema might look like this:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI

</egXML>
This is clearer than the DTD method, as it loads files
containing definitions from explicit URLs. It is then possible to override
any patterns in the included files; so the following schema
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
[ define [ name = "mentioned" notAllowed [ ] ] ]
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI

</egXML>
loads the <ident>header</ident> module, but then redefines the meaning of
<gi>mentioned</gi> to be the special RELAXNG pattern
<val>notAllowed</val>. This is a powerful and elegant mechanism; the
only downside is that you must understand the inner structure of the
TEI modules.</p>
        <p>RELAXNG patterns are defined for the TEI as follows:
<list type='unordered'>
          <item>Each element, macro and class identifies the module it is part
of; this determines which schema file its definition is written to.</item>
          <item>Every macro (defined by a <gi>macroSpec</gi> in the source) has
a RELAXNG pattern of the same name. e.g.
<egXML xmlns='http://www.tei-c.org/ns/Examples'>macro.glossSeq = altIdent?, equiv*, gloss?, desc?</egXML>
This can be redefined as desired.
</item>
          <item>Class specifications generate a number of patterns, depending on
their type:
<list type='ordered'>
            <item>An attribute class generates a pattern which references
the definition of each of the class attributes.</item>
            <item>Each attribute generates a pattern.</item>
            <item>A model class generates a pattern with an initial value of
<val>notAllowed</val></item>
          </list>
Thus the <ident>att.timed</ident> attribute class generates
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
tei.timed.attributes =
  tei.timed.attribute.start,
  tei.timed.attribute.end,
  tei.timed.attribute.dur
tei.timed.attribute.start =
  attribute start { datatype.uri }?
tei.timed.attribute.end =
  attribute end { datatype.uri }?
tei.timed.attribute.dur =
  attribute dur { xsd:duration }?
</egXML>
while the
<ident>model.listLike</ident> model class generates 
<egXML xmlns='http://www.tei-c.org/ns/Examples'>model.listLike = notAllowed</egXML>
</item>
          <item>Every element generates at least three patterns; the first
defines the element itself, the second defines its content, and the third its
attributes. For example, the top-level element <gi>TEI</gi> is defined with:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
TEI =
  element TEI { TEI.content, TEI.attributes }
TEI.content = tei.teiHeader, tei.teiText
TEI.attributes =
  [ a:defaultValue = "5.0" ] attribute version { xsd:decimal }?,
  [ a:defaultValue = "TEI" ] attribute TEIform { text }?

</egXML>
Each of these can be redefined
separately. In addition, for each model class of which the element is
a member, it generates an addition to the class pattern. Thus
<gi>biblItem</gi> is a member of the 
<ident>model.biblLike</ident>, 
<ident>att.declarable</ident>, and 
<ident>att.typed</ident> classes, so it produces:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
tei.bibl |= biblItem
tei.declarable |= biblItem
tei.typed |= biblItem
</egXML>
so that any reference to <code>model.biblLike</code> will now allow for
<gi>biblItem</gi> too.
</item>
        </list>
</p>
      </div>

      <div>
        <head>Working with the DTD subset</head>
        <p>It is also possible to work with DTD modules,
although the TEI does not recommend this any more.
You specify which modules of the TEI you want
to use by means of the DTD internal subset. A minimal TEI
document using this method might start as follows:
<egXML
          xmlns='http://www.tei-c.org/ns/Examples'
        ><![CDATA[<!DOCTYPE TEI SYSTEM "http://www.tei-c.org/release/xml/tei/schema/dtd/tei.dtd" [
<!ENTITY % TEI.header "INCLUDE">
<!ENTITY % TEI.core "INCLUDE">
<!ENTITY % TEI.textstructure "INCLUDE">
]>
<TEI xmlns="http://www.tei-c.org/ns/1.0">]]></egXML>
This loads the obligatory modules <ident>header</ident>,
<ident>core</ident>, and <ident>textstructure</ident> by setting the
corresponding parameter entity to <val>INCLUDE</val>.
</p>

        <p> There is a parameter entity for each module(created by prefixing
the module name with <code>TEI.</code>, so we could request
the <ident>linking</ident> module to be loaded by adding
<egXML xmlns='http://www.tei-c.org/ns/Examples'><![CDATA[<!ENTITY % TEI.linking "INCLUDE">]]></egXML> to the DTD
subset. It is also possible to disable particular elements from the
modules by setting a parameter corresponding to the element. So
<egXML xmlns='http://www.tei-c.org/ns/Examples'><![CDATA[<!ENTITY % ab "IGNORE" >]]></egXML> would remove
<gi>ab</gi> from the list of allowed elements. Although this type of
customisation is useful, it is not possible to use the method to add
new elements, change attributes, or manipulate classes. That sort of
change requires a deeper understanding of writing DTD extensions,
beyond the scope of this introduction.</p>
      </div>

      <div xml:id='romaweb'>
        <head>Roma (web application)</head>
        <p>The Roma web application provides a way to specify what you want in
an ODD specification without having to write the XML code. It does
not cover everything which is possible in the ODD language, but should
provide a convenient interface for most tasks.</p>

        <p>Roma can be initialized with a suggested minimal ODD specification,
or from an existing ODD XML file. This allows you to do some work with
Roma, save the state of the ODD specification, and then reload it for
more changes in  a later session. <ptr target='#roma_start' /> shows
the initial dialogue.</p>

        <p>The main Roma screen lets you choose
between nine activities:
<list type='gloss'>
          <label>New</label>
          <item>Start a new schema specification.</item>
          <label>Save</label>
          <item>Save the current state of the specification
(you will be prompted for a file name to save it as; the suggested
name is taken from the <ident>ident</ident> attribute of the
<gi>schemaSpec</gi>, which defaults to <val>myTei</val>.</item>
          <label>Customize </label>
          <item>As shown in <ptr target='#roma_customize' />, this screen lets you specify metadata
about the schema (name, authorship, licensing) and the language in
which you want Roma to operate (for example, <ptr target='#roma_in_french' />
shows Roma in French).</item>
          <label>Modules</label>
          <item>Set and maintain the modules which
will be included in the schema; <ptr target='#roma_modules' />
shows the schema with the standard modules, plus manuscript
description. If you click on a module name, you can edit a list of the
elements which appear in that module (<ptr target='#roma_change_module' />), marking them to be included or
excluded from the schema; clicking in the rightmost link next to each
element lets you edit the attributes for that element.</item>
          <label>Add Elements</label>
          <item>Create a new element (<ptr target='#roma_add_element' />); note
that when you come to specify the content model of the element, you
can choose to reference any of the existing macros, one of the model
classes,
or construct your own in RELAXNG XML syntax. The TEI classes and
macros are explained in a little more detail in <ptr target='#classes' />
and <ptr target='#macros' />.
You have to create each attribute separately (<ptr target='#roma_new_attribute' />).</item>
          <label>Change Classes</label>
          <item>List the attribute classes 
(<ptr target='#roma_change_class_atts' />).
If you click on the name of a class, the standard TEI
Guidelines documentation for it is displayed (<ptr target='#roma_show_class' />);
clicking the link on the right lets you edit the attributes for that
class (<ptr target='#roma_edit_class_atts' />).</item>
          <label>Language</label>
          <item>Select the language for automatic
internationalisation (see <ptr target='#i18n' />).</item>
          <label>Schema</label>
          <item>Create a schema (<ptr target='#roma_schema_select' />); you can choose between Relax NG
(XML syntax), Relax NG (compact syntax), W3C Schema, and DTD.</item>
          <label>Documentation</label>
          <item>Weave the ODD specification into
documentation in a variety of formats (<ptr target='#roma_generate_doc' />).</item>
          <label>Help</label>
          <item>Turn on help for each screen.</item>
        </list>
</p>

        <figure xml:id='roma_start'>
          <head>Roma: opening dialogue</head>
          <graphic width='6in' url='figures/roma_start.png' />
        </figure>

        <figure xml:id='roma_customize'>
          <head>Roma: schema customisation summary</head>
          <graphic width='6in' url='figures/roma_customize.png' />
        </figure>

        <figure xml:id='roma_modules'>
          <head>Roma: selecting modules</head>
          <graphic width='6in' url='figures/roma_modules.png' />
        </figure>

        <figure xml:id='roma_change_module'>
          <head>Roma: changing elements in a module</head>
          <graphic width='6in' url='figures/roma_change_module.png' />
        </figure>

        <figure xml:id='roma_add_element'>
          <head>Roma: adding a new element</head>
          <graphic width='6in' url='figures/roma_add_element.png' />
        </figure>

        <figure xml:id='roma_show_class'>
          <head>Roma: display of class details</head>
          <graphic width='6in' url='figures/roma_show_class.png' />
        </figure>

        <figure xml:id='roma_change_class_atts'>
          <head>Roma: changing attribute classes</head>
          <graphic width='6in' url='figures/roma_change_class_atts.png' />
        </figure>

        <figure xml:id='roma_edit_class_atts'>
          <head>Roma: editing class attributes</head>
          <graphic width='6in' url='figures/roma_edit_class_atts.png' />
        </figure>

        <figure xml:id='roma_new_attribute'>
          <head>Roma: adding a new attribute</head>
          <graphic width='6in' url='figures/roma_new_attribute.png' />
        </figure>

        <figure xml:id='roma_schema_select'>
          <head>Roma: selecting output schema language</head>
          <graphic width='6in' url='figures/roma_schema_select.png' />
        </figure>

        <figure xml:id='roma_generate_doc'>
          <head>Roma: generating documentation (choice of formats)</head>
          <graphic width='6in' url='figures/roma_generate_doc.png' />
        </figure>

        <figure xml:id='roma_in_french'>
          <head>Roma: interface in French</head>
          <graphic width='6in' url='figures/roma_in_french.png' />
        </figure>
      </div>

      <div xml:id='romacommandline'>
        <head>Roma (command line)</head>
        <p>An ODD specification can be processed in a scripting environment
by using the <ident type='software'>roma</ident> command-line script. This takes
the form:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>  
Usage: roma [options] schemaspec [output_directory]
  options, shown with defaults:
  --xsl=/usr/share/xml/tei/stylesheet
  --teiserver=http://tei.oucs.ox.ac.uk/Query/
  --localsource=  # local copy of P5 sources
  options, binary switches:
  --doc              # create expanded documented ODD (TEI Lite XML)
  --lang=LANG        # language for names of attrbutes and elements
  --doclang=LANG     # language for documentation
  --dochtml          # create HTML version of doc
  --patternprefix=STRING # prefix relax patterns with STRING
  --docpdf           # create PDF version of doc
  --nodtd            # suppress DTD creation
  --norelax          # suppress RELAXNG creation
  --noxsd            # suppress W3C XML Schema creation
  --noteic           # suppress TEI-specific features
  --debug            # leave temporary files, etc.

</egXML>
By default the script creates DTD, XSD and RELAXNG schemas, each
of these can be suppressed if needed, and a set of summary
documentation can be created. The <ident>xsl</ident> and
<ident>teiserver</ident>
options point to resources which <ident type='software'>roma</ident> needs to do
its job; if you have a local copy of the TEI XSL stylesheets, or a
local TEI eXist database, you can make the script independent of web access.
</p>
      </div>

      <div>
        <head>Making use of non-TEI schemas</head>
        <p>The TEI was designed to capture all the vagaries of literary and
linguistic <emph>text</emph>; it does not attempt to describe other
specialised descriptive languages, such as those for chemistry,
mathematics, and vector graphics, or the technical vocabulary of
fields like law, health care and computer science. Some of the areas
have been addressed as thoroughly as the TEI in their own
standards. But what if we want to write a composite document mixing
material from two fields? Since all the TEI elements are in their own
XML namespace, it is easy to write a document which interleaves TEI
markup with markup from another namespace, as in this example of TEI
and Docbook:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <p xmlns='http://www.tei-c.org/ns/1.0' xml:base='examples/docbookntei1.xml'>
The button on our web page shows the the date of the manuscript:
<guibutton xmlns:dbk='http://docbook.org/docbook-ng'>
            <date calendar='Julian' value='1732-02-22'>Feb. 11, 1731/32, O.S.</date>
          </guibutton>
Note that the representation is as found in the text, not normalized.
</p>
        </egXML>
But what about validating this XML against a schema? Using the
Namespace-based Validation Dispatching Language (see <ptr
          target='http://www.nvdl.org/'
        />), we can validate the two languages
separately, but we also want
a TEI customisation which checks where insert of
<soCalled>foreign</soCalled>
elements is permitted.
This means importing another schema, and changing one or more TEI
classes to allow for the new element(s). If it is also required that 
TEI elements be allowed inside the elements of the other namespace,
we also have to modify the other namespace. </p>
        <p>Two common cases which do not require interleaving are:
<list type='ordered'>
          <item>redefining the  content of <gi>formula</gi> to 
allow for MathML markup.</item>
          <item>redefining the content of <gi>figure</gi> to allow SVG
markup.</item>
        </list>
In each case, we first need a <gi>moduleRef</gi> which loads the
external schema in RELAXNG format: <egXML xmlns='http://www.tei-c.org/ns/Examples'><![CDATA[<moduleRef
url="mathml2-main.rng"/> <moduleRef url="svg-main.rng"/>]]></egXML>
These schemas can be downloaded from <ptr target='http://www.w3.org/Math/' /> and <ptr
          target='http://www.w3.org/TR/SVG11/'
        />; note that they may each need a
small fix to remove the RELAXNG <gi>start</gi> pattern, as this causes
a conflict with the TEI definition. These define respectively two
patterns called <val>mathml.math</val> and <val>svg.svg</val>, which we
can proceed to add to TEI content models.
<list type='unordered'>
          <item>For MathML, we can redefine an existing macro which
is already provided as a hook inside the content of <gi>formula</gi>:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <macroSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              type='pe'
              ident='datatype.Formula'
              mode='change'
              xml:base='examples/addmath.xml'
            >
              <content>
                <rng:ref name='mathml.math' />
              </content>
            </macroSpec>
          </egXML>
</item>
          <item>For SVG, we need to change the model of <gi>figure</gi>, simply
adding a reference to <val>svg.svg</val> at the end of a <gi>choice</gi> list:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <elementSpec ident='figure' mode='change' xml:base='examples/addsvg.xml'>
              <content>
                <rng:zeroOrMore xmlns:rng='http://relaxng.org/ns/structure/1.0'>
                  <rng:choice>
                    <rng:ref name='model.Incl' />
                    <rng:ref name='figure' />
                    <rng:ref name='figDesc' />
                    <rng:ref name='graphic' />
                    <rng:ref name='head' />
                    <rng:ref name='p' />
                    <rng:ref name='svg.svg' />
                  </rng:choice>
                </rng:zeroOrMore>
              </content>
            </elementSpec>
          </egXML>
</item>
        </list>
</p>
      </div>

      <div xml:id='i18n'>
        <head>Internationalisation</head>
        <p>A common requirement for changing existing elements is
to make  the visible names suit a local language.
If we want to use the TEI in an entirely Spanish-speaking
environment, it can be useful to have a copy of the TEI schema
with all the names converted to Spanish. Documents can be created
and edited using this schema, and then translated back to the
canonical form for long-term archiving or distribution.</p>

        <p>These translations are possible because the TEI
defines names in English for elements and attributes, but does not use
these names directly in content models for other elements. This means
that the names can be changed without breaking the rest of the
system. For example, the content model for <gi>series</gi> is
<egXML xmlns='http://www.tei-c.org/ns/Examples'>series.content =
  (text
   | model.gLike
   | title
   | editor
   | respStmt
   | biblScope
   | model.global)*
</egXML>
but the <q>title</q> here refers to the <emph>pattern</emph> called
<q>title</q>; this is defined with:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>title =  element title { title.content, title.attributes }</egXML>
If we change it to 
<egXML xmlns='http://www.tei-c.org/ns/Examples'>title =  element titulo { title.content, title.attributes }</egXML>
the definition for <gi>series</gi> will still work, and the pointers
to the content and attributes of <q>title</q> remain correct. </p>
        <p>If we create documents using this schema, how can we be
sure the back translation is easy? Because we can always
go back to the source of the customization to find the original name.</p>

        <p>The translation process in ODD is simple. Each element or attribute
affected must be supplied in <val>change</val> mode, with simply
an <gi>altIdent</gi> provided. For example, here are some translations
into Spanish:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <schemaSpec xml:base='examples/spanish.xml'>
            <elementSpec ident='quote' module='core' mode='change'>
              <altIdent type='lang'>cita</altIdent>
            </elementSpec>
            <elementSpec ident='cit' module='core' mode='change'>
              <altIdent type='lang'>citaCompl</altIdent>
            </elementSpec>
            <elementSpec ident='mentioned' module='core' mode='change'>
              <altIdent type='lang'>mencionado</altIdent>
            </elementSpec>
            <elementSpec ident='when' module='linking' mode='change'>
              <altIdent type='lang'>cuando</altIdent>
              <attList>
                <attDef mode='change' ident='unit'>
                  <altIdent type='lang'>unidad</altIdent>
                </attDef>
              </attList>
            </elementSpec>
          </schemaSpec>
        </egXML>
Notice that each <gi>attDef</gi> element must also specify
<val>change</val> mode, as well as the parent <gi>elementSpec</gi>.</p>

        <p>Constructing specifications like this by hand is both tedious and
error-prone, and it would be unwise for each separate project to make
its own translations. The TEI Consortium therefore maintains a set of
translated names<note place='foot'>A project initiated by Alejandro
Bia, and extended by Sebastian Rahtz and Arno Mittelbach.</note> (at
the time of writing, into Spanish, Catalan, French (partial) and
German), and a utility to generate the appropriate ODD code for
elements from all the modules you have selected.  The
<ident type='software'>Roma</ident> application automates this to choosing from a drop
down list (<ptr target='#roma_lang_select' />).
<figure xml:id='roma_lang_select'>
          <graphic width='6in' url='figures/roma_lang_select.png' />
          <head>Choosing language for names in <ident>Roma</ident></head>
        </figure>
The effect of using a translated schema is shown in <ptr target='#oxygen_edit_spanish' />; the <ident
        >oXygen</ident> editor is
shown editing <title>Hamlet</title> with Spanish element and attribute
names. 
<figure xml:id='oxygen_edit_spanish'>
          <graphic width='6in' url='figures/oxygen_edit_spanish.png' />
          <head>Editing TEI text using a schema translated to Spanish</head>
        </figure>
</p>
      </div>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' ?>
<!-- $Date$, $Author$, $Revision$ -->
<TEI xmlns:xi='http://www.w3.org/2001/XInclude' xmlns='http://www.tei-c.org/ns/1.0'>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI Customisation Handbook</title>
        <author>Sebastian Rahtz</author>
      </titleStmt>
      <publicationStmt>
        <p />
      </publicationStmt>
      <sourceDesc>
        <p />
      </sourceDesc>
    </fileDesc>
    <profileDesc />
  </teiHeader>
  <text>
    <body>
      <div>
        <head>Introduction</head>
        <p>This document describes how to produce a customisation of the TEI
P5 schema. From the start, the TEI was intended to be used as a set of
building blocks for creating a schema suitable for a particular
project. This is in keeping with the TEI philosophy of providing a
vocabulary for describing texts, not dictating precisely what those
texts must contain or might have contained. This means that it is
<emph>likely</emph>, not just <emph>possible</emph>, that you will
want to have a tailored view of the TEI.</p>

        <p>What do we mean by a <soCalled>customisation</soCalled>? It is
important to understand that there is no single DTD or schema which is
the TEI; you always choose from the available modules (there are
currently 22 of them, listed in <ptr target='#tab_modlist' />) those
that you want, with the caveat that the three modules
<ident>core</ident>, <ident>header</ident> and
<ident>textstructure</ident> (and <ident>tei</ident>, when using
RELAXNG) should always be chosen unless you are doing something
seriously arcane (elements in these modules are referred to throughout
the other modules in a promiscuous fashion). </p>

        <p>There are three ways of customising the TEI:
<list type='ordered'>
          <item>Writing a high-level specification for a view of the TEI, and generating
an <foreign>ad hoc</foreign> DTD or schema; this is the preferred method.
</item>
          <item>Using the DTD modules, and specifying 
in the document DTD subset which features you want activated. </item>
          <item>Using the RELAXNG modules, and writing a wrapper schema.</item>
        </list>
Note that it is not possible at present to use W3C Schema modules
for customization.</p>

        <p>Although there is no default schema, TEI P5 does provide a number
of example customizations which may very well meet your needs:
<list type='unordered'>
          <item>tei_bare: TEI Absolutely Bare</item>
          <item>teilite: TEI Lite</item>
          <item>tei_corpus: TEI for Linguistic Corpora</item>
          <item>tei_ms: TEI for Manuscript Description</item>
          <item>tei_drama: TEI with Drama</item>
          <item>tei_speech: TEI for Speech Representation</item>
          <item>tei_odds: TEI for authoring ODD</item>
          <item>tei_allPlus: TEI with maximal setup, plus external additions</item>
          <item>tei_svg: TEI with SVG</item>
          <item>tei_math: TEI with MathML</item>
          <item>tei_xinclude: TEI with XInclude (experimental)</item>
          <item>tei_dictionaries: TEI for Dictionaries (experimental)</item>
        </list>
</p>

        <p>Even when you have decided that, for instance, your
application will make use of <ident>msdescription</ident> and
<ident>linking</ident> modules, you may also want to
<list type='unordered'>
          <item>remove elements from some of the modules which you do not expect
to use (it often confuses people editing XML text when they are
offered too big a choice of elements)</item>
          <item>rename elements (see <ptr target='#i18n' /> for more discussion of
this)</item>
          <item>add, delete or change (perhaps to make the datatype stricter)
attributes for existing elements
</item>
          <item>add new elements, and insert them into the TEI class
system</item>
        </list>
We will be seeing examples of each of these in the following sections.</p>

        <tei:table
          xmlns:tei='http://www.tei-c.org/ns/1.0'
          rend='rules'
          xml:id='tab_modlist'
          xml:base='examples/modules.xml'
        >
          <tei:head>The TEI modules.</tei:head>
          <tei:row>
            <tei:cell>analysis</tei:cell>
            <tei:cell>Simple analytic mechanisms</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>certainty</tei:cell>
            <tei:cell>Certainty and uncertainty</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>core</tei:hi>
            </tei:cell>
            <tei:cell>Elements common to all TEI documents</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>corpus</tei:cell>
            <tei:cell>Header extensions for corpus texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>declarefs</tei:cell>
            <tei:cell>Feature system declarations</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>dictionaries</tei:cell>
            <tei:cell>Printed dictionaries</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>drama</tei:cell>
            <tei:cell>Performance texts</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>figures</tei:cell>
            <tei:cell>Tables, formulae, and figures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>gaiji</tei:cell>
            <tei:cell>Character and glyph documentation</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>header</tei:hi>
            </tei:cell>
            <tei:cell>The TEI Header</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>iso-fs</tei:cell>
            <tei:cell>Feature structures</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>linking</tei:cell>
            <tei:cell>Linking, segmentation and alignment</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>msdescription</tei:cell>
            <tei:cell>Manuscript Description</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>namesdates</tei:cell>
            <tei:cell>Names and dates</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>nets</tei:cell>
            <tei:cell>Graphs, networks and trees</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>spoken</tei:cell>
            <tei:cell>Transcribed Speech</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>tagdocs</tei:cell>
            <tei:cell>Documentation of TEI modules</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>tei</tei:hi>
            </tei:cell>
            <tei:cell>Declarations for datatypes, classes, and macros available to all
TEI modules</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>textcrit</tei:cell>
            <tei:cell>Text criticism</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>
              <tei:hi>textstructure</tei:hi>
            </tei:cell>
            <tei:cell>Default
text structure</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>transcr</tei:cell>
            <tei:cell>Transcription of primary sources</tei:cell>
          </tei:row>
          <tei:row>
            <tei:cell>verse</tei:cell>
            <tei:cell>Verse structures</tei:cell>
          </tei:row>
        </tei:table>
      </div>

      <div>
        <head>Writing ODD specifications</head>

        <p>The recommended way to customise the TEI is to create a formal
specification for your needs, as an XML document using TEI markup;
this can compiled into a suitable DTD, RELAXNG schema or W3C Schema,
using the <ident type='software'>Roma</ident> program. This is a web program,
where you can fill in simple forms to say what you want to
do. Advanced users can create the ODD by hand using normal XML editing
tools.</p>

        <p>If, however, you intend to make extensive use of the TEI in
conjunction with other schemas written in RELAXNG, working directly
with the RELAXNG modules is probably the best skill to learn. Typical
TEI users are more likely to work solely within the confines of the
TEI, and need to use DTDs and W3C Schema as well as RELAXNG, and so
writing customisations in the TEI's own language is usually
better.</p>

        <p>There are several
important reasons why this high-level method is recommended:
<list type='ordered'>
          <item>It is independent of the schema type (DTD, RELAXNG schema, W3C schema)</item>
          <item>It lets you document your work using the familiar TEI markup.</item>
          <item>It provides full access to the TEI class system.</item>
          <item>The <ident type='software'>Roma</ident> utilities generate a single,
portable, schema file which you can transfer to other people without
worrying about link dependencies.</item>
        </list>
The TEI markup used to write the specification is known as ODD
(<hi>O</hi>ne <hi>D</hi>ocument <hi>D</hi>oes it all<note
          place='foot'
        >The concepts of ODD were devised and implemented by Lou
Burnard and Michael Sperberg-McQueen early in the development of the
TEI. The language developed over time as the TEI was put together, and
one form of it was documented in the TEI Guidelines (versions 3 and
4); unfortunately, that version of the markup was not what was
actually used to write the TEI Guidelines, which diverged into a more
complex scheme. For version 5 of the TEI, the entire ODD language was
heavily revised and simplified by a working group led by Sebastian
Rahtz, and the Guidelines themselves brought into conformance with
it.</note>) An ODD specification is a normal TEI XML document which
makes use of the <ident>tagdocs</ident> module. This adds a series of
elements which are used to specify a new schema, and modifications to
the TEI element structure. It is described in detail in the TEI
Guidelines chapter <title>Documentation Elements</title>, so only a
brief summary will be given here.</p>

        <p>A TEI schema is defined by a <gi>schemaSpec</gi>
element containing an arbitrary mixture of explicit declarations for
objects (i.e. elements, classes, or macro specifications)
and references to other objects containing such declarations. In
simplified form, the data model is
<egXML xmlns='http://www.tei-c.org/ns/Examples'>schemaSpec = 
  (moduleRef | elementSpec | macroSpec | classSpec )*</egXML>
where <gi>elementSpec</gi>, <gi>macroSpec</gi> and  <gi>classSpec</gi>
contain definitions of TEI objects. <gi>moduleRef</gi> references groups
of existing definitions, in one of two ways:
<list type='ordered'>
          <item>If the <ident>key</ident> attribute is provided, it refers to
the TEI name for a module, and details of that are accessed from the
TEI web service database (which may be a local installation).</item>
          <item>If the <ident>url</ident> attribute is provided, it refers to an
external file of schema definitions in the RELAXNG language (this is
used to pull in non-TEI schemas)</item>
        </list>
</p>

        <p>In the simplest case, a user-defined schema might simply combine
all the declarations from some nominated modules:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <TEI xmlns='http://www.tei-c.org/ns/1.0' xml:base='examples/odd1.xml'>
            <teiHeader>
              <fileDesc>
                <titleStmt>
                  <title>TEI with simple setup</title>
                  <author>Sebastian Rahtz</author>
                </titleStmt>
                <publicationStmt>
                  <p>freely available</p>
                </publicationStmt>
                <sourceDesc>
                  <p>Written from scratch.</p>
                </sourceDesc>
              </fileDesc>
            </teiHeader>
            <text>
              <body>
                <schemaSpec ident='oddex1' start='TEI'>
                  <moduleRef key='header' />
                  <moduleRef key='core' />
                  <moduleRef key='tei' />
                  <moduleRef key='textstructure' />
                </schemaSpec>
              </body>
            </text>
          </TEI>
        </egXML>
Note that this is a normal TEI document, with a metadata header.
In the other examples that follow, we will usually omit the outer TEI 
wrapper and just show the <gi>schemaSpec</gi> element.</p>

        <p>An ODD processor, given such a document, will combine the
declarations which belong to the named modules, and deliver the result
as a schema of some requested type. It might also generate documentation for
all (and only) the elements declared by those modules.
The <ident>start</ident> attribute of <gi>schemaSpec</gi> is used to
specify in a RELAXNG schema which elements are valid entry points.</p>

        <p>You can address individual elements or classes of modules by the
adding <gi>elementSpec</gi>, <gi>classSpec</gi> or <gi>macroSpec</gi>
elements after <gi>moduleRef</gi>. Each of these must have a
<ident>mode</ident> attribute on it, which can take four values:
<list type='gloss'>
          <label>add</label>
          <item>the object is entirely new. </item>
          <label>replace</label>
          <item>the object entirely replaces the existing
object with the same <ident>ident</ident>.</item>
          <label>delete</label>
          <item>all references to the  original object with the same 
<ident>ident</ident> are removed from the schema.</item>
          <label>change</label>
          <item>child elements of the
object which appear in the original specification are replaced by 
the versions in the new specification. This may be at any level, as we
will see in examples below.</item>
        </list>
It is
an error to provide <val>replace</val>, <val>delete</val> or
<val>change</val> versions for objects which do not already exist
in the TEI, and an error to add something with the same
<ident>ident</ident> attribute as an existing object in the TEI.</p>

        <div>
          <head>Adding new elements</head>
          <p>A schema can include declarations for new elements, as in
the following example:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              ident='oddex1.5'
              start='TEI'
              xml:base='examples/odd1.5.xml'
            >
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <elementSpec ident='soundClip' mode='add'>
                <classes>
                  <memberOf key='model.pPart.data' />
                </classes>
                <content>
                  <rng:text />
                </content>
              </elementSpec>
            </schemaSpec>
          </egXML>
A declaration for the element <gi>soundClip</gi>, which is not defined in the TEI
scheme, will be added to the output schema. This element will also be added to
the existing TEI class <ident>model.pPart.data</ident>, and will thus be
avilable in TEI conformant documents.</p>

          <p>In the following example
we add a new element <gi>rebirth</gi> which is modelled on the existing
<gi>birth</gi> element:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              ident='oddex4'
              start='TEI'
              xml:base='examples/odd4.xml'
            >
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <moduleRef key='corpus' />
              <elementSpec ident='rebirth' mode='add'>
                <gloss>Rebirth details</gloss>
                <desc>contains information about a soul's rebirth, such as its date
    and place.</desc>
                <classes>
                  <memberOf key='model.persEventLike' />
                  <memberOf key='att.editLike' />
                  <memberOf key='att.datable' />
                  <memberOf key='att.naming' />
                </classes>
                <content>
                  <rng:ref name='macro.phraseSeq' />
                </content>
              </elementSpec>
            </schemaSpec>
          </egXML>
There are usually four parts to such an
element definition:
<list type='ordered'>
            <item>An identifier (in this case the value <val>rebirth</val> for
the <ident>ident</ident> attribute).</item>
            <item>Documentation (the <gi>gloss</gi> and <gi>desc</gi>
elements)</item>
            <item>Declaration of which classes this element is to be a member of
(<ident>att.datable</ident>
and <ident>att.naming</ident>); this is the same as <gi>birth</gi>,
which we have to find out by looking at the definition of that </item>
            <item>The content model for the element, here the general purpose
pattern <ident>macro.phraseSeq</ident></item>
          </list>
There is no need to specify a module for the element to appear in, as
this would not be used for anything.</p>
        </div>

        <div>
          <head>Removing elements</head>
          <p>Specifing that we do not want  some of the elements to appear in
our final schema is easy:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec ident='oddex2' start='TEI' xml:base='examples/odd2.xml'>
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <elementSpec ident='headItem' mode='delete' module='core' />
              <elementSpec ident='headLabel' mode='delete' module='core' />
              <elementSpec ident='hyphenation' mode='delete' module='header' />
            </schemaSpec>
          </egXML>
Note that no child elements of the deleted object are needed, or  taken
notice of. </p>
        </div>

        <div>
          <head>Changing existing elements</head>

          <p>When we come to <emph>changing</emph> existing elements, the
specification looks a little more complex:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec ident='oddex3' start='TEI' xml:base='examples/odd3.xml'>
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <elementSpec ident='div' mode='change'>
                <attList>
                  <attDef ident='type' usage='req' mode='change'>
                    <gloss>You must indicate the level of the
	section</gloss>
                    <datatype>
                      <rng:ref xmlns:rng='http://relaxng.org/ns/structure/1.0' name='datatype.Code' />
                    </datatype>
                    <valList type='closed' mode='replace'>
                      <valItem ident='section'>
                        <gloss>1st level section</gloss>
                      </valItem>
                      <valItem ident='subsection'>
                        <gloss>2nd level section</gloss>
                      </valItem>
                      <valItem ident='subsubsection'>
                        <gloss>3rd level section</gloss>
                      </valItem>
                    </valList>
                  </attDef>
                </attList>
              </elementSpec>
            </schemaSpec>
          </egXML>
In this example, we are changing the behaviour of the <gi>div</gi>
element so that the <ident>type</ident> attribute (inherited from the
class <ident>att.divLike</ident>) is mandatory and chosen from a fixed
set of values. The <val>change</val> value for <ident>mode</ident>
must be supplied on each identifiable part of the object which is to
change. So the <gi>elementSpec</gi> itself is in <val>change</val>
mode, plus the <gi>attDef</gi> for <ident>type</ident>, while the
<gi>valList</gi> is in <val>replace</val> mode. The elements we
have <emph>not</emph> specified any change for 
(examples, references, etc) are copied from the
original.</p>

          <p>Change mode can apply to classes as well as elements. In the
following example, we remove a set of attributes which are provided
for any element which is a member of the <ident>att.linking</ident> class:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <schemaSpec ident='oddex5' start='TEI' xml:base='examples/odd5.xml'>
              <moduleRef key='header' />
              <moduleRef key='core' />
              <moduleRef key='tei' />
              <moduleRef key='textstructure' />
              <moduleRef key='linking' />
              <classSpec module='linking' ident='att.global.linking' mode='change'>
                <attList>
                  <attDef ident='corresp' mode='delete' />
                  <attDef ident='synch' mode='delete' />
                  <attDef ident='sameAs' mode='delete' />
                  <attDef ident='copyOf' mode='delete' />
                  <attDef ident='next' mode='delete' />
                  <attDef ident='prev' mode='delete' />
                  <attDef ident='exclude' mode='delete' />
                  <attDef ident='select' mode='delete' />
                </attList>
              </classSpec>
            </schemaSpec>
          </egXML>
If you want to change which elements <emph>belong</emph> to 
<ident>add.linking</ident>, you must change the <gi>classes</gi>
element of each of the elements separately.</p>
        </div>

        <div>
          <head>Adding new elements in in a different namespace</head>

          <p>A good example of this would be if you wanted to use the W3C XInclude
scheme in your XML. This is a way of referring to  external files to be 
transcluded (DTD users will be familiar with the use of file entities
to perform this job). This document, for example, pulls in a 
table (created by an automatic process) by using this piece of code:
<egXML
            xmlns='http://www.tei-c.org/ns/Examples'
          ><![CDATA[<include href="examples/modules.xml" xmlns="http://www.w3.org/2001/XInclude"/>]]></egXML>
Since the <gi>include</gi> could occur anywhere, we want to add it to
a TEI class which is referenced almost everywhere;
<ident>model.inter</ident> does this job nicely. We could pull in an
external schema which defines <gi>include</gi>, but it may be amusing
to define it ourselves using this <gi>elementSpec</gi>:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <elementSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              ident='xinclude'
              mode='add'
              ns='http://www.w3.org/2001/XInclude'
              xml:base='examples/odd6.xml'
            >
              <altIdent>include</altIdent>
              <classes>
                <memberOf key='model.common' />
              </classes>
              <content>
                <rng:optional>
                  <rng:element name='fallback' ns='http://www.w3.org/2001/XInclude'>
                    <rng:zeroOrMore>
                      <rng:element>
                        <rng:anyName />
                        <rng:zeroOrMore>
                          <rng:attribute>
                            <rng:anyName />
                          </rng:attribute>
                        </rng:zeroOrMore>
                      </rng:element>
                    </rng:zeroOrMore>
                  </rng:element>
                </rng:optional>
              </content>
              <attList>
                <attDef ident='href' usage='req'>
                  <datatype>
                    <rng:data type='anyURI' />
                  </datatype>
                </attDef>
                <attDef ident='parse'>
                  <datatype>
                    <rng:choice>
                      <rng:value>xml</rng:value>
                      <rng:value>text</rng:value>
                    </rng:choice>
                  </datatype>
                  <defaultVal>xml</defaultVal>
                </attDef>
                <attDef ident='xpointer'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='encoding'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='accept'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='accept-charset'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
                <attDef ident='accept-language'>
                  <datatype>
                    <rng:text />
                  </datatype>
                </attDef>
              </attList>
            </elementSpec>
          </egXML>
Note the new <ident>ns</ident> attribute on <gi>elementSpec</gi> 
which says that this element is not to be defined in the default (TEI)
namespace, and the use of the shorthand RELAXNG method of inline
element definition of <gi>fallback</gi> within the <gi>include</gi>
element. </p>
        </div>

        <div>
          <head>Processing your ODD specification</head>

          <p>When you are done customizing, you can turn your ODD into schemas
or DTDs for use with XML editors or validators, or create schema
documentation showing the specification for your elements and
classes. Both of these tasks are the job of the
<ident type='software'>Roma</ident> family of software. This consists of a set
of XSLT transformations to manipulate ODD XML files, a script to run
them in the right way (see <ptr target='#romacommandline' />), and a
form-filling web application (see <ptr target='#romaweb' />) to help
you develop the ODD XML and run the transformations.</p>
        </div>
      </div>

      <div>
        <head>Working with RELAXNG schema modules</head>
        <p>If you want to use the RELAXNG schema modules,<note
          place='foot'
        >Examples of RELAXNG in this section are presented
using the compact syntax; when you write TEI customisations in the
ODD system, it is necessary to use the XML syntax.</note> you must always
write a wrapper schema, selecting the appropriate modules. Thus a minimal TEI
schema might look like this:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI

</egXML>
This is clearer than the DTD method, as it loads files
containing definitions from explicit URLs. It is then possible to override
any patterns in the included files; so the following schema
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
namespace ns1 = "http://www.tei-c.org/ns/1.0"
namespace rng = "http://relaxng.org/ns/structure/1.0"

include "http://www.tei-c.org/schema/relaxng/header.rnc" inherit = ns1
[ define [ name = "mentioned" notAllowed [ ] ] ]
include "http://www.tei-c.org/schema/relaxng/core.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/tei.rnc" inherit = ns1
include "http://www.tei-c.org/schema/relaxng/textstructure.rnc" inherit = ns1
start = TEI

</egXML>
loads the <ident>header</ident> module, but then redefines the meaning of
<gi>mentioned</gi> to be the special RELAXNG pattern
<val>notAllowed</val>. This is a powerful and elegant mechanism; the
only downside is that you must understand the inner structure of the
TEI modules.</p>
        <p>RELAXNG patterns are defined for the TEI as follows:
<list type='unordered'>
          <item>Each element, macro and class identifies the module it is part
of; this determines which schema file its definition is written to.</item>
          <item>Every macro (defined by a <gi>macroSpec</gi> in the source) has
a RELAXNG pattern of the same name. e.g.
<egXML xmlns='http://www.tei-c.org/ns/Examples'>macro.glossSeq = altIdent?, equiv*, gloss?, desc?</egXML>
This can be redefined as desired.
</item>
          <item>Class specifications generate a number of patterns, depending on
their type:
<list type='ordered'>
            <item>An attribute class generates a pattern which references
the definition of each of the class attributes.</item>
            <item>Each attribute generates a pattern.</item>
            <item>A model class generates a pattern with an initial value of
<val>notAllowed</val></item>
          </list>
Thus the <ident>att.timed</ident> attribute class generates
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
tei.timed.attributes =
  tei.timed.attribute.start,
  tei.timed.attribute.end,
  tei.timed.attribute.dur
tei.timed.attribute.start =
  attribute start { datatype.uri }?
tei.timed.attribute.end =
  attribute end { datatype.uri }?
tei.timed.attribute.dur =
  attribute dur { xsd:duration }?
</egXML>
while the
<ident>model.listLike</ident> model class generates 
<egXML xmlns='http://www.tei-c.org/ns/Examples'>model.listLike = notAllowed</egXML>
</item>
          <item>Every element generates at least three patterns; the first
defines the element itself, the second defines its content, and the third its
attributes. For example, the top-level element <gi>TEI</gi> is defined with:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
TEI =
  element TEI { TEI.content, TEI.attributes }
TEI.content = tei.teiHeader, tei.teiText
TEI.attributes =
  [ a:defaultValue = "5.0" ] attribute version { xsd:decimal }?,
  [ a:defaultValue = "TEI" ] attribute TEIform { text }?

</egXML>
Each of these can be redefined
separately. In addition, for each model class of which the element is
a member, it generates an addition to the class pattern. Thus
<gi>biblItem</gi> is a member of the 
<ident>model.biblLike</ident>, 
<ident>att.declarable</ident>, and 
<ident>att.typed</ident> classes, so it produces:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
tei.bibl |= biblItem
tei.declarable |= biblItem
tei.typed |= biblItem
</egXML>
so that any reference to <code>model.biblLike</code> will now allow for
<gi>biblItem</gi> too.
</item>
        </list>
</p>
      </div>

      <div>
        <head>Working with the DTD subset</head>
        <p>It is also possible to work with DTD modules,
although the TEI does not recommend this any more.
You specify which modules of the TEI you want
to use by means of the DTD internal subset. A minimal TEI
document using this method might start as follows:
<egXML
          xmlns='http://www.tei-c.org/ns/Examples'
        ><![CDATA[<!DOCTYPE TEI SYSTEM "http://www.tei-c.org/release/xml/tei/schema/dtd/tei.dtd" [
<!ENTITY % TEI.header "INCLUDE">
<!ENTITY % TEI.core "INCLUDE">
<!ENTITY % TEI.textstructure "INCLUDE">
]>
<TEI xmlns="http://www.tei-c.org/ns/1.0">]]></egXML>
This loads the obligatory modules <ident>header</ident>,
<ident>core</ident>, and <ident>textstructure</ident> by setting the
corresponding parameter entity to <val>INCLUDE</val>.
</p>

        <p> There is a parameter entity for each module(created by prefixing
the module name with <code>TEI.</code>, so we could request
the <ident>linking</ident> module to be loaded by adding
<egXML xmlns='http://www.tei-c.org/ns/Examples'><![CDATA[<!ENTITY % TEI.linking "INCLUDE">]]></egXML> to the DTD
subset. It is also possible to disable particular elements from the
modules by setting a parameter corresponding to the element. So
<egXML xmlns='http://www.tei-c.org/ns/Examples'><![CDATA[<!ENTITY % ab "IGNORE" >]]></egXML> would remove
<gi>ab</gi> from the list of allowed elements. Although this type of
customisation is useful, it is not possible to use the method to add
new elements, change attributes, or manipulate classes. That sort of
change requires a deeper understanding of writing DTD extensions,
beyond the scope of this introduction.</p>
      </div>

      <div xml:id='romaweb'>
        <head>Roma (web application)</head>
        <p>The Roma web application provides a way to specify what you want in
an ODD specification without having to write the XML code. It does
not cover everything which is possible in the ODD language, but should
provide a convenient interface for most tasks.</p>

        <p>Roma can be initialized with a suggested minimal ODD specification,
or from an existing ODD XML file. This allows you to do some work with
Roma, save the state of the ODD specification, and then reload it for
more changes in  a later session. <ptr target='#roma_start' /> shows
the initial dialogue.</p>

        <p>The main Roma screen lets you choose
between nine activities:
<list type='gloss'>
          <label>New</label>
          <item>Start a new schema specification.</item>
          <label>Save</label>
          <item>Save the current state of the specification
(you will be prompted for a file name to save it as; the suggested
name is taken from the <ident>ident</ident> attribute of the
<gi>schemaSpec</gi>, which defaults to <val>myTei</val>.</item>
          <label>Customize </label>
          <item>As shown in <ptr target='#roma_customize' />, this screen lets you specify metadata
about the schema (name, authorship, licensing) and the language in
which you want Roma to operate (for example, <ptr target='#roma_in_french' />
shows Roma in French).</item>
          <label>Modules</label>
          <item>Set and maintain the modules which
will be included in the schema; <ptr target='#roma_modules' />
shows the schema with the standard modules, plus manuscript
description. If you click on a module name, you can edit a list of the
elements which appear in that module (<ptr target='#roma_change_module' />), marking them to be included or
excluded from the schema; clicking in the rightmost link next to each
element lets you edit the attributes for that element.</item>
          <label>Add Elements</label>
          <item>Create a new element (<ptr target='#roma_add_element' />); note
that when you come to specify the content model of the element, you
can choose to reference any of the existing macros, one of the model
classes,
or construct your own in RELAXNG XML syntax. The TEI classes and
macros are explained in a little more detail in <ptr target='#classes' />
and <ptr target='#macros' />.
You have to create each attribute separately (<ptr target='#roma_new_attribute' />).</item>
          <label>Change Classes</label>
          <item>List the attribute classes 
(<ptr target='#roma_change_class_atts' />).
If you click on the name of a class, the standard TEI
Guidelines documentation for it is displayed (<ptr target='#roma_show_class' />);
clicking the link on the right lets you edit the attributes for that
class (<ptr target='#roma_edit_class_atts' />).</item>
          <label>Language</label>
          <item>Select the language for automatic
internationalisation (see <ptr target='#i18n' />).</item>
          <label>Schema</label>
          <item>Create a schema (<ptr target='#roma_schema_select' />); you can choose between Relax NG
(XML syntax), Relax NG (compact syntax), W3C Schema, and DTD.</item>
          <label>Documentation</label>
          <item>Weave the ODD specification into
documentation in a variety of formats (<ptr target='#roma_generate_doc' />).</item>
          <label>Help</label>
          <item>Turn on help for each screen.</item>
        </list>
</p>

        <figure xml:id='roma_start'>
          <head>Roma: opening dialogue</head>
          <graphic width='6in' url='figures/roma_start.png' />
        </figure>

        <figure xml:id='roma_customize'>
          <head>Roma: schema customisation summary</head>
          <graphic width='6in' url='figures/roma_customize.png' />
        </figure>

        <figure xml:id='roma_modules'>
          <head>Roma: selecting modules</head>
          <graphic width='6in' url='figures/roma_modules.png' />
        </figure>

        <figure xml:id='roma_change_module'>
          <head>Roma: changing elements in a module</head>
          <graphic width='6in' url='figures/roma_change_module.png' />
        </figure>

        <figure xml:id='roma_add_element'>
          <head>Roma: adding a new element</head>
          <graphic width='6in' url='figures/roma_add_element.png' />
        </figure>

        <figure xml:id='roma_show_class'>
          <head>Roma: display of class details</head>
          <graphic width='6in' url='figures/roma_show_class.png' />
        </figure>

        <figure xml:id='roma_change_class_atts'>
          <head>Roma: changing attribute classes</head>
          <graphic width='6in' url='figures/roma_change_class_atts.png' />
        </figure>

        <figure xml:id='roma_edit_class_atts'>
          <head>Roma: editing class attributes</head>
          <graphic width='6in' url='figures/roma_edit_class_atts.png' />
        </figure>

        <figure xml:id='roma_new_attribute'>
          <head>Roma: adding a new attribute</head>
          <graphic width='6in' url='figures/roma_new_attribute.png' />
        </figure>

        <figure xml:id='roma_schema_select'>
          <head>Roma: selecting output schema language</head>
          <graphic width='6in' url='figures/roma_schema_select.png' />
        </figure>

        <figure xml:id='roma_generate_doc'>
          <head>Roma: generating documentation (choice of formats)</head>
          <graphic width='6in' url='figures/roma_generate_doc.png' />
        </figure>

        <figure xml:id='roma_in_french'>
          <head>Roma: interface in French</head>
          <graphic width='6in' url='figures/roma_in_french.png' />
        </figure>
      </div>

      <div xml:id='romacommandline'>
        <head>Roma (command line)</head>
        <p>An ODD specification can be processed in a scripting environment
by using the <ident type='software'>roma</ident> command-line script. This takes
the form:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>  
Usage: roma [options] schemaspec [output_directory]
  options, shown with defaults:
  --xsl=/usr/share/xml/tei/stylesheet
  --teiserver=http://tei.oucs.ox.ac.uk/Query/
  --localsource=  # local copy of P5 sources
  options, binary switches:
  --doc              # create expanded documented ODD (TEI Lite XML)
  --lang=LANG        # language for names of attrbutes and elements
  --doclang=LANG     # language for documentation
  --dochtml          # create HTML version of doc
  --patternprefix=STRING # prefix relax patterns with STRING
  --docpdf           # create PDF version of doc
  --nodtd            # suppress DTD creation
  --norelax          # suppress RELAXNG creation
  --noxsd            # suppress W3C XML Schema creation
  --noteic           # suppress TEI-specific features
  --debug            # leave temporary files, etc.

</egXML>
By default the script creates DTD, XSD and RELAXNG schemas, each
of these can be suppressed if needed, and a set of summary
documentation can be created. The <ident>xsl</ident> and
<ident>teiserver</ident>
options point to resources which <ident type='software'>roma</ident> needs to do
its job; if you have a local copy of the TEI XSL stylesheets, or a
local TEI eXist database, you can make the script independent of web access.
</p>
      </div>

      <div>
        <head>Making use of non-TEI schemas</head>
        <p>The TEI was designed to capture all the vagaries of literary and
linguistic <emph>text</emph>; it does not attempt to describe other
specialised descriptive languages, such as those for chemistry,
mathematics, and vector graphics, or the technical vocabulary of
fields like law, health care and computer science. Some of the areas
have been addressed as thoroughly as the TEI in their own
standards. But what if we want to write a composite document mixing
material from two fields? Since all the TEI elements are in their own
XML namespace, it is easy to write a document which interleaves TEI
markup with markup from another namespace, as in this example of TEI
and Docbook:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <p xmlns='http://www.tei-c.org/ns/1.0' xml:base='examples/docbookntei1.xml'>
The button on our web page shows the the date of the manuscript:
<guibutton xmlns:dbk='http://docbook.org/docbook-ng'>
            <date calendar='Julian' value='1732-02-22'>Feb. 11, 1731/32, O.S.</date>
          </guibutton>
Note that the representation is as found in the text, not normalized.
</p>
        </egXML>
But what about validating this XML against a schema? Using the
Namespace-based Validation Dispatching Language (see <ptr
          target='http://www.nvdl.org/'
        />), we can validate the two languages
separately, but we also want
a TEI customisation which checks where insert of
<soCalled>foreign</soCalled>
elements is permitted.
This means importing another schema, and changing one or more TEI
classes to allow for the new element(s). If it is also required that 
TEI elements be allowed inside the elements of the other namespace,
we also have to modify the other namespace. </p>
        <p>Two common cases which do not require interleaving are:
<list type='ordered'>
          <item>redefining the  content of <gi>formula</gi> to 
allow for MathML markup.</item>
          <item>redefining the content of <gi>figure</gi> to allow SVG
markup.</item>
        </list>
In each case, we first need a <gi>moduleRef</gi> which loads the
external schema in RELAXNG format: <egXML
          xmlns='http://www.tei-c.org/ns/Examples'
        ><![CDATA[<moduleRef
url="mathml2-main.rng"/> <moduleRef url="svg-main.rng"/>]]></egXML>
These schemas can be downloaded from <ptr target='http://www.w3.org/Math/' /> and <ptr
          target='http://www.w3.org/TR/SVG11/'
        />; note that they may each need a
small fix to remove the RELAXNG <gi>start</gi> pattern, as this causes
a conflict with the TEI definition. These define respectively two
patterns called <val>mathml.math</val> and <val>svg.svg</val>, which we
can proceed to add to TEI content models.
<list type='unordered'>
          <item>For MathML, we can redefine an existing macro which
is already provided as a hook inside the content of <gi>formula</gi>:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <macroSpec
              xmlns:rng='http://relaxng.org/ns/structure/1.0'
              type='pe'
              ident='datatype.Formula'
              mode='change'
              xml:base='examples/addmath.xml'
            >
              <content>
                <rng:ref name='mathml.math' />
              </content>
            </macroSpec>
          </egXML>
</item>
          <item>For SVG, we need to change the model of <gi>figure</gi>, simply
adding a reference to <val>svg.svg</val> at the end of a <gi>choice</gi> list:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
            <elementSpec ident='figure' mode='change' xml:base='examples/addsvg.xml'>
              <content>
                <rng:zeroOrMore xmlns:rng='http://relaxng.org/ns/structure/1.0'>
                  <rng:choice>
                    <rng:ref name='model.Incl' />
                    <rng:ref name='figure' />
                    <rng:ref name='figDesc' />
                    <rng:ref name='graphic' />
                    <rng:ref name='head' />
                    <rng:ref name='p' />
                    <rng:ref name='svg.svg' />
                  </rng:choice>
                </rng:zeroOrMore>
              </content>
            </elementSpec>
          </egXML>
</item>
        </list>
</p>
      </div>

      <div xml:id='i18n'>
        <head>Internationalisation</head>
        <p>A common requirement for changing existing elements is
to make  the visible names suit a local language.
If we want to use the TEI in an entirely Spanish-speaking
environment, it can be useful to have a copy of the TEI schema
with all the names converted to Spanish. Documents can be created
and edited using this schema, and then translated back to the
canonical form for long-term archiving or distribution.</p>

        <p>These translations are possible because the TEI
defines names in English for elements and attributes, but does not use
these names directly in content models for other elements. This means
that the names can be changed without breaking the rest of the
system. For example, the content model for <gi>series</gi> is
<egXML xmlns='http://www.tei-c.org/ns/Examples'>series.content =
  (text
   | model.gLike
   | title
   | editor
   | respStmt
   | biblScope
   | model.global)*
</egXML>
but the <q>title</q> here refers to the <emph>pattern</emph> called
<q>title</q>; this is defined with:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>title =  element title { title.content, title.attributes }</egXML>
If we change it to 
<egXML xmlns='http://www.tei-c.org/ns/Examples'>title =  element titulo { title.content, title.attributes }</egXML>
the definition for <gi>series</gi> will still work, and the pointers
to the content and attributes of <q>title</q> remain correct. </p>
        <p>If we create documents using this schema, how can we be
sure the back translation is easy? Because we can always
go back to the source of the customization to find the original name.</p>

        <p>The translation process in ODD is simple. Each element or attribute
affected must be supplied in <val>change</val> mode, with simply
an <gi>altIdent</gi> provided. For example, here are some translations
into Spanish:
<egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <schemaSpec xml:base='examples/spanish.xml'>
            <elementSpec ident='quote' module='core' mode='change'>
              <altIdent type='lang'>cita</altIdent>
            </elementSpec>
            <elementSpec ident='cit' module='core' mode='change'>
              <altIdent type='lang'>citaCompl</altIdent>
            </elementSpec>
            <elementSpec ident='mentioned' module='core' mode='change'>
              <altIdent type='lang'>mencionado</altIdent>
            </elementSpec>
            <elementSpec ident='when' module='linking' mode='change'>
              <altIdent type='lang'>cuando</altIdent>
              <attList>
                <attDef mode='change' ident='unit'>
                  <altIdent type='lang'>unidad</altIdent>
                </attDef>
              </attList>
            </elementSpec>
          </schemaSpec>
        </egXML>
Notice that each <gi>attDef</gi> element must also specify
<val>change</val> mode, as well as the parent <gi>elementSpec</gi>.</p>

        <p>Constructing specifications like this by hand is both tedious and
error-prone, and it would be unwise for each separate project to make
its own translations. The TEI Consortium therefore maintains a set of
translated names<note place='foot'>A project initiated by Alejandro
Bia, and extended by Sebastian Rahtz and Arno Mittelbach.</note> (at
the time of writing, into Spanish, Catalan, French (partial) and
German), and a utility to generate the appropriate ODD code for
elements from all the modules you have selected.  The
<ident type='software'>Roma</ident> application automates this to choosing from a drop
down list (<ptr target='#roma_lang_select' />).
<figure xml:id='roma_lang_select'>
          <graphic width='6in' url='figures/roma_lang_select.png' />
          <head>Choosing language for names in <ident>Roma</ident></head>
        </figure>
The effect of using a translated schema is shown in <ptr target='#oxygen_edit_spanish' />; the <ident
        >oXygen</ident> editor is
shown editing <title>Hamlet</title> with Spanish element and attribute
names. 
<figure xml:id='oxygen_edit_spanish'>
          <graphic width='6in' url='figures/oxygen_edit_spanish.png' />
          <head>Editing TEI text using a schema translated to Spanish</head>
        </figure>
</p>
      </div>
    </body>
  </text>
</TEI>

`````
