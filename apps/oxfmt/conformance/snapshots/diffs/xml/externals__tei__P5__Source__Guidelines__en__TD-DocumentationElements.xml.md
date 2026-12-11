# externals/tei/P5/Source/Guidelines/en/TD-DocumentationElements.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -2754,10 +2754,9 @@
         </alternate>
       </content></egXML>
       (or, to use RELAX NG compact syntax,
       <code>( hi | it | bo )</code>).
-      However, a content model of <code
-      ><![CDATA[<classRef
+      However, a content model of <code><![CDATA[<classRef
       expand="sequence"/>]]></code> would be equivalent to the
       following explicit content model:
       <egXML
         xmlns="http://www.tei-c.org/ns/Examples"

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:rng="http://relaxng.org/ns/structure/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xmlns:xi="http://www.w3.org/2001/XInclude"
  type="div1"
  xml:id="TD"
  n="27"
>
  <head>Documentation Elements</head>
  <p
  >This chapter describes a module which may be used for the documentation of the XML elements and element
    classes which make up any markup scheme, in particular that described by the TEI Guidelines, and also for
    the automatic generation of schemas or DTDs conforming to that documentation. It should be used also by
    those wishing to customize or modify these Guidelines in a conformant manner, as further described in
    chapters <ptr target="#MD" /> and <ptr
      target="#CF"
    /> and may also be useful in the documentation of any
    other comparable encoding scheme, even though it contains some aspects which are specific to the TEI and
    may not be generally applicable.</p>
  <p
  >An overview of the kind of processing environment envisaged for the module described by this chapter may
    be helpful. In the remainder of this chapter we refer to software which provides such a processing
    environment as an <term>ODD processor</term>.<note
      place="bottom"
    >ODD is short for <q>One Document Does it
        all</q>, and was the name invented by the original TEI Editors for the predecessor of the system
      currently used for this purpose. See further <ptr
        target="#Burnard1995b"
      /> and <ptr
        target="#TD-BIBL-01"
      />.</note> Like any other piece of XML software, an ODD processor may be instantiated in many ways: the
    current system uses a number of XSLT stylesheets which are freely available from the TEI, but this
    specification makes no particular assumptions about the tools which will be used to provide an ODD
    processing environment.</p>
  <p
  >As the name suggests, an ODD processor uses a single XML document to generate multiple outputs. These
    outputs will include: <list rend="bulleted">
      <item
      >formal reference documentation for elements, attributes, element classes, patterns, etc. such as
        those provided in <ptr target="#REF-ELEMENTS" /> below;</item>
      <item
      >detailed descriptive documentation, embedding some parts of the formal reference documentation,
        such as the tag description lists provided in this and other chapters of these Guidelines;</item>
      <item
      >declarative code for one or more XML schema languages, such as RELAX NG, W3C Schema, ISO
        Schematron, or DTD.</item>
      <!-- item>declarative code for fragments which can be assembled to make up
an XML Document Type Declaration.</item-->
    </list>
  </p>
  <p
  >The input required to generate these outputs consists of running prose, and special purpose elements
    documenting the components (elements, classes, etc.) which are to be declared in the chosen schema
    language. All of this input is encoded in XML using elements defined in this chapter. In order to support
    more than one schema language, these elements constitute a comparatively high-level model which can then
    be mapped by an ODD processor to the specific constructs appropriate for the schema language in use.
    Although some modern schema languages such as RELAX NG or W3C Schema natively support self-documentary
    features of this kind, we have chosen to retain the ODD model, if only for reasons of compatibility with
    earlier versions of these Guidelines. For reasons of backwards compatibility, the ISO standard XML schema
    language RELAX NG (<ptr
      target="http://www.relaxng.org"
    />) may be used as a means of declaring content
    models and datatypes, but it is also possible to express content models using native TEI XML constructs.
    We also use the ISO Schematron language to define additional constraints beyond those expressed in the
    content model, as further discussed in <ptr
      target="#TDTAGCONS"
    /> below.</p>
  <p>In the TEI system, a <term
    >schema</term> is built by combining element and attribute declarations, more
    or less as required. Each element is documented by an appropriate <term
    >specification element</term> and
    has an identifier unique across the whole TEI scheme. For convenience, these specifications are grouped
    into a number of discrete <term
    >modules</term>, which can also be combined more or less as required. Each
    major chapter of these Guidelines defines a distinct module. Each module declares a number of
      <term
    >elements</term> specific to that module, and may also populate particular <term
    >classes</term>.
    All classes are available globally, irrespective of the module in which they are declared; particular
    modules extend the meaning of a class by adding elements or attributes to it. Wherever possible, element
    content models are defined in terms of classes rather than in terms of specific elements. Modules can also
    declare particular <term
    >patterns</term>, which act as short-cuts for commonly used content models or
    class references.</p>
  <p
  >In the present chapter, we discuss the components needed to support this system. In addition, section
      <ptr
      target="#TDphrase"
    /> discusses some general purpose elements which may be useful in any kind of
    technical documentation, wherever there is need to talk about technical features of an XML encoding such
    as element names and attributes. Section <ptr
      target="#TDmodules"
    /> discusses the elements which are used
    to document XML <term
    >modules</term> and their high-level components. Section <ptr
      target="#TDcrystals"
    />
    discusses the elements which document XML elements and their attributes, element classes, and generic
    patterns or macros. Finally, section <ptr
      target="#TDformal"
    /> provides a summary overview of the elements
    provided by this module.</p>
  <div type="div2" xml:id="TDphrase">
    <head>Phrase Level Documentary Elements</head>
    <div type="div3" xml:id="TDphraseTE">
      <head>Phrase Level Terms</head>
      <p
      >In any kind of technical documentation, the following phrase-level elements may be found useful for
        marking up strings of text which need to be distinguished from the running text because they come from
        some formal language: <specList>
          <specDesc key="code" atts="lang" />
          <specDesc key="ident" />
        </specList> Like other phrase-level elements used to indicate the semantics of a typographically
        distinct string, these are members of the <ident
          type="class"
        >model.emphLike</ident> class. They are
        available anywhere that running prose is permitted when the module defined by this chapter is included
        in a schema.</p>
      <p>The <gi>code</gi> and <gi
        >ident</gi> elements are intended for use when citing brief passages in some
        formal language such as a programming language, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-mq"
          source="#UND"
        >
          <p>If the variable <ident
            >z</ident> has a value of zero, a statement such as <code
            >x=y/z</code> will
            usually cause a fatal error.</p>
        </egXML>
      </p>
      <p
      >If the cited phrase is a mathematical or chemical formula, the more specific <gi
        >formula</gi> element
        defined by the <ident type="module">figures</ident> module (<ptr
          target="#FTFOR"
        />) may be more
        appropriate.</p>
      <p
      >A further group of similar phrase-level elements is also defined for the special case of representing
        parts of an XML document: <specList>
          <specDesc key="att" />
          <specDesc key="gi" />
          <specDesc key="tag" />
          <specDesc key="val" />
        </specList> These elements constitute the <ident
          type="class"
        >model.phrase.xml</ident> class, which is
        also a subclass of <ident
          type="class"
        >model.phrase</ident>. They are also available anywhere that
        running prose is permitted when the module defined by this chapter is included in a schema.</p>
      <p
      >As an example of the recommended use of these elements, we quote from an imaginary TEI working paper:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-ak"
          source="#NONE"
        ><p>The <gi>gi</gi> element is used to tag element
            names when they appear in the text; the <gi
            >tag</gi> element however is used to show how a tag as
            such might appear. So one might talk of an occurrence of the <gi
            >blort</gi> element which had been
            tagged <tag>blort type='runcible'</tag>. The <att
            >type</att> attribute may take any name token as
            value; the default value is <val
            >spqr</val>, in memory of its creator.</p></egXML>
      </p>
      <p
      >Within technical documentation, it is also often necessary to provide more extended examples of usage
        or to present passages of markup for discussion. The following special elements are provided for these
        purposes: <specList>
          <specDesc key="eg" />
          <specDesc key="egXML" />
        </specList>
      </p>
      <p>Like the <gi>code</gi> element, the <gi
        >egXML</gi> element is used to mark strings of formal code, or
        passages of XML markup. The <gi
        >eg</gi> element may be used to enclose any kind of example, which will
        typically be rendered as a distinct block, possibly using particular formatting conventions, when the
        document is processed. It is a specialized form of the more general <gi
        >q</gi> element provided by the
        TEI core module. In documents containing examples of XML markup, the <gi
        >egXML</gi> element should be
        used for preference, as further discussed below in <ptr
          target="#TDeg"
        />, since the content of this
        element can be checked for well-formedness.</p>
      <p>These elements are added to the class <ident
          type="class"
        >model.egLike</ident> when this module is
        included in a schema. That class is a part of the general <ident
          type="class"
        >model.inter</ident>
        class, thus permitting <gi>eg</gi> or <gi
        >egXML</gi> elements to appear either within or between
        paragraph-like elements.</p>
    </div>
    <div type="div3" xml:id="TDphraseEA">
      <head>Element and Attribute Descriptions</head>
      <p
      >Within the body of a document using this module, the following elements may be used to reference
        parts of the specification elements discussed in section <ptr
          target="#TDcrystals"
        />, in particular
        the brief prose descriptions these provide for elements and attributes. <specList
        >
          <specDesc key="specList" />
          <specDesc key="specDesc" atts="atts" />
        </specList>
      </p>
      <p>TEI practice recommends that a <gi
        >specList</gi> listing the elements under discussion introduce each
        subsection of a module's documentation. The source for the present section, for example, begins as
        follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseEA-egXML-jl"
          source="#SELF"
        >
          <div>
            <head>Element and Attribute Descriptions</head>
            <p
            >Within the body of a document using this module, the following elements may be used to reference parts of the specification elements
discussed in section <ptr
                target="#TDcrystals"
              />, in particular the brief prose descriptions these provide for elements and attributes.
              <specList>
                <specDesc key="specList" />
                <specDesc key="specDesc" atts="atts" />
              </specList></p>
            <p>TEI practice recommends that a <gi
              >specList</gi> listing the elements under … </p>
            <!-- ... -->
          </div>
        </egXML>
      </p>
      <p>When formatting the <gi
        >ptr</gi> element in this example, an ODD processor might simply generate the
        section number and title of the section referred to, perhaps additionally inserting a link to the
        section. In a similar way, when processing the <gi
        >specDesc</gi> elements, an ODD processor may
        recover relevant details of the elements being specified (<gi
        >specList</gi> and <gi>specDesc</gi> in
        this case) from their associated declaration elements: typically, the details recovered will include a
        brief description of the element and its attributes. These, and other data, will be stored in a
        specification element elsewhere within the current document, or they may be supplied by the ODD
        processor in some other way, for example from a database. For this reason, the link to the required
        specification element is always made using a TEI-defined key rather than an XML IDREF value. The ODD
        processor uses this key as a means of accessing the specification element required. There is no
        requirement that this be performed using the XML ID/IDREF mechanism, but there is an assumption that
        the identifier be unique.</p>
      <p>A <gi
        >specDesc</gi> generates in the documentation the identifier, and also the contents of the
          <gi
        >desc</gi> child of whatever specification element is indicated by its <att
        >key</att> attribute,
        as in the example above. Documentation for any attributes specified by the <att
        >atts</att> attribute
        will also be generated as an associated attribute list.</p>
      <specGrp xml:id="TDSG1" n="Phrase-level elements for tag documentation">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/att.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/code.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/eg.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/egXML.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/gi.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/ident.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/tag.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/val.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specList.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specDesc.xml"
        />
      </specGrp>
    </div>
  </div>
  <div type="div2" xml:id="TDmodules">
    <head>Modules and Schemas</head>
    <p
    >As mentioned above, the primary purpose of this module is to facilitate the documentation and creation
      of an XML schema derived from the TEI Guidelines. The following elements are provided for this purpose: <specList
      >
        <specDesc key="schemaSpec" />
        <specDesc key="moduleSpec" />
        <specDesc key="moduleRef" atts="include except" />
        <specDesc key="specGrp" />
        <specDesc key="specGrpRef" />
        <specDesc key="attRef" />
        <specDesc key="elementRef" />
      </specList>
      <!-- HIC DESUNT MULTA --> A <term
      >module</term> is a convenient way of grouping together element and
      other declarations, and of associating an externally-visible name with the resulting group. A
        <term
      >specification group</term> performs essentially the same function, but the resulting group is
      not accessible outside the scope of the ODD document in which it is defined, whereas a module can be
      accessed by name from any TEI schema specification. Elements, and their attributes, element classes, and
      patterns are all individually documented using further elements described in section <ptr
        target="#TDcrystals"
      /> below; part of that specification includes the name of the module to which the
      component belongs.</p>
    <p
    >An ODD processor generating XML DTD or schema fragments from a document marked up according to the
      recommendations of this chapter will generate such fragments for each <gi
      >moduleSpec</gi> element found.
      For example, the chapter documenting the TEI module for names and dates contains a module specification
      like the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-au"
        source="#SELF"
      >
        <moduleSpec ident="namesdates">
          <idno type="FPI">Names and Dates</idno>
          <desc>Additional elements for names and dates</desc>
        </moduleSpec>
      </egXML>
       together with specifications for all the elements, classes, and patterns which make up that module,
      expressed using <gi>elementSpec</gi>, <gi>classSpec</gi>, or <gi
      >macroSpec</gi> elements as appropriate.
      (These elements are discussed in section <ptr
        target="#TDcrystals"
      /> below.) Each of those
      specifications carries a <att
      >module</att> attribute, the value of which is <code>namesdates</code>. An
      ODD processor encountering the <gi
      >moduleSpec</gi> element above can thus generate a schema fragment for
      the TEI <ident
        type="module"
      >namesdates</ident> module that includes declarations for all the elements
      (etc.) which reference it.</p>
    <p
    >In most realistic applications, it will be desirable to combine more than one module together to form a
      complete <term
      >schema</term>. A schema consists of references to one or more modules or specification
      groups, and may also contain explicit declarations or redeclarations of elements (see further <ptr
        target="#TDbuild"
      />). Any combination of modules can be used to create a schema <note
        place="bottom"
      >The distinction between base and additional tagsets in earlier versions of the TEI scheme has not
        been carried forward into P5.</note>
    </p>
    <p
    >A schema can combine references to TEI modules with references to other (non-TEI) modules using
      different namespaces, for example to include mathematical markup expressed using MathML in a TEI
      document. By default, the effect of combining modules is to allow all of the components declared by the
      constituent modules to coexist (where this is syntactically possible: where it is not—for example,
      because of name clashes—a schema cannot be generated). It is also possible to over-ride declarations
      contained by a module, as further discussed in section <ptr
        target="#TDbuild"
      /></p>
    <p
    >It is often convenient to describe and operate on sets of declarations smaller than the whole, and to
      document them in a specific order: such collections are called <term
      >specGrps</term> (specification
      groups). Individual <gi
      >specGrp</gi> elements are identified using the global <att>xml:id</att>
      attribute, and may then be referenced from any point in an ODD document using the <gi
      >specGrpRef</gi>
      element. This is useful if, for example, it is desired to describe particular groups of elements in a
      specific sequence. Note however that the order in which element declarations appear within the schema
      code generated from an ODD file element is not in general affected by the order of declarations within a
        <gi>specGrp</gi>.</p>
    <p
    >An ODD processor will generate a piece of schema code corresponding with the declarations contained by
      a <gi
      >specGrp</gi> element in the documentation being output, and a cross-reference to such a piece of
      schema code when processing a <gi
      >specGrpRef</gi>. For example, if the input text reads
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-yd"
        source="#NONE"
      ><p>This module contains three red elements: <specGrp xml:id="RED">
            <elementSpec ident="beetroot"><!-- ... --></elementSpec>
            <elementSpec ident="east"><!-- ... --></elementSpec>
            <elementSpec ident="rose"><!-- ... --></elementSpec>
          </specGrp> and two blue ones: <specGrp xml:id="BLUE">
            <elementSpec ident="sky"><!-- ... --></elementSpec>
            <elementSpec ident="bayou"><!-- ... --></elementSpec>
          </specGrp></p>
      </egXML>
       then the output documentation will replace the two <gi
      >specGrp</gi> elements above with a
      representation of the schema code declaring the elements <gi
        scheme="imaginary"
      >beetroot</gi>, <gi scheme="imaginary">east</gi>, and <gi
        scheme="imaginary"
      >rose</gi> and that declaring the elements <gi
        scheme="imaginary"
      >sky</gi> and <gi
        scheme="imaginary"
      >bayou</gi> respectively. Similarly, if the
      input text contains elsewhere a passage such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-oo"
        source="#NONE"
      ><div>
          <head>An overview of the imaginary module</head>
          <p
          >The imaginary module contains declarations for coloured things: <specGrpRef
              target="#RED"
            />
            <specGrpRef target="#BLUE" />
          </p>
        </div></egXML>
       then the <gi
      >specGrpRef</gi> elements may be replaced by an appropriate piece of reference text such as
        <q
      >The RED elements were declared in section 4.2 above</q>, or even by a copy of the relevant
      declarations. As stated above, the order of declarations within the imaginary module described above
      will not be affected in any way. Indeed, it is possible that the imaginary module will contain
      declarations not present in any specification group, or that the specification groups will refer to
      elements that come from different modules. Specification groups are always local to the document in
      which they are defined, and cannot be referenced externally (unlike modules).</p>
    <specGrp xml:id="TDSG2" n="Modules and Specification Groups">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/schemaSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrp.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrpRef.xml"
      />
      <!--&stringVal;-->
    </specGrp>
  </div>
  <div type="div2" xml:id="TDcrystals">
    <head>Specification Elements</head>
    <p
    >The following elements are used to specify elements, classes, patterns, and datatypes: <specList
      >
        <specDesc key="elementSpec" />
        <specDesc key="classSpec" atts="generate" />
        <specDesc key="macroSpec" />
        <specDesc key="dataSpec" />
      </specList>
    </p>
    <p>Unlike most elements in the TEI scheme, each of these <soCalled
      >specification elements</soCalled> has a
      fairly rigid internal structure consisting of a large number of child elements which are always
      presented in the same
      order.
      Furthermore, since these elements all describe markup objects in broadly similar ways, they have several
      child elements in common. In the remainder of this chapter, we discuss first the elements which are
      common to all the specification elements, and then those which are specific to a particular type.</p>
    <p
    >Specification elements may appear at any point in an ODD document, both between and within paragraphs
      as well as inside a <gi
      >specGrp</gi> element, but the specification element for any particular component
      may only appear once (except in the case where a modification is being defined; see further <ptr
        target="#TDbuild"
      />). The order in which they appear will not affect the order in which they are
      presented within any schema module generated from the document. In documentation mode, however, an ODD
      processor will output the schema declarations corresponding with a specification element at the point in
      the text where they are encountered, provided that they are contained by a <gi
      >specGrp</gi> element,
      <!--. It will usually be convenient to group such declarations
together in some kind of logical sequence using the <gi>specGrp</gi>
element -->
      as discussed in the previous section. An ODD processor will also associate all declarations found with
      the nominated module, thus including them within the schema code generated for that module, and it will
      also generate a full reference description for the object concerned in a catalogue of markup objects.
      These latter two actions always occur irrespective of whether or not the declaration is included in a
        <gi>specGrp</gi>.</p>
    <specGrp xml:id="TDSG3" n="Specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroSpec.xml"
      />
    </specGrp>
  </div>
  <div type="div3" xml:id="TDcrystalsCE">
    <head>Common Elements</head>
    <p
    >This section discusses the child elements common to all of the specification elements; some of these
      are defined in the core module (<ptr
        target="#COHTG"
      />). These child elements are used to specify the
      naming, description, exemplification, and classification of the specification elements.</p>
    <div type="div4" xml:id="TDcrystalsCEdc">
      <head>Description of Components</head>
      <p>
        <specList>
          <specDesc key="gloss" />
          <specDesc key="desc" />
          <specDesc key="equiv" atts="uri filter name predicate" />
          <specDesc key="altIdent" />
          <specDesc key="listRef" />
          <specDesc key="remarks" />
        </specList>
      </p>
      <p>The <gi
        >gloss</gi> element may be used to provide a brief explanation for the name of the object if
        this is not self-explanatory. For example, the specification for the element <gi
        >ab</gi> used to mark
        arbitrary blocks of text begins as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-gu"
        ><elementSpec module="linking" ident="ab">
            <gloss>anonymous block</gloss>
            <!--... -->
          </elementSpec></egXML>
         A <gi
        >gloss</gi> may also be supplied for an attribute name or an attribute value in similar
        circumstances:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-vf"
        ><valList type="open">
            <valItem ident="susp">
              <gloss>suspension</gloss>
              <desc
              >the abbreviation provides the first letter(s) of the word or phrase, omitting the
                remainder.</desc>
            </valItem>
            <valItem ident="contr">
              <gloss>contraction</gloss>
              <desc>the abbreviation omits some letter(s) in the middle.</desc>
            </valItem>
            <!--...-->
          </valList></egXML>
      </p>
      <p>Note that the <gi
        >gloss</gi> element is needed to explain the significance of the identifier for an
        item only when this is not apparent, for example because it is abbreviated, as in the above example.
        It should not be used to provide a full description of the intended meaning (this is the function of
        the <gi
        >desc</gi> element), nor to comment on equivalent values in other schemes (this is the purpose
        of the <gi
        >equiv</gi> element), nor to provide alternative versions of the <att
        >ident</att> attribute
        value in other languages (this is the purpose of the <gi
        >altIdent</gi> element).</p>
      <p>The contents of the <gi
        >desc</gi> element provide a brief characterization of the intended function
        of the object being documented in a form that permits its quotation out of context, as in the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ly"
        ><elementSpec module="core" ident="foreign">
            <!--... -->
            <desc
              xml:lang="en"
              versionDate="2007-07-21"
            >identifies a word or phrase as belonging to some
              language other than that of the surrounding text. </desc>
            <!--... -->
          </elementSpec></egXML>
         By convention, a <gi
        >desc</gi> element begins with a verb such as <mentioned
        >contains</mentioned>,
          <mentioned>indicates</mentioned>, <mentioned
        >specifies</mentioned>, etc. and contains a single
        clause.</p>
        <p>Both the <gi>gloss</gi> and <gi>desc</gi> elements (in
        addition to <gi>exemplum</gi>, <gi>remarks</gi>, and
        <gi>valDesc</gi>) are members of <ident
          type="class"
        >att.translatable</ident>, and thus carry the
        <att>versionDate</att> attributre. Where specifications are
        supplied in multiple languages, these elements may be repeated
        as often as needed. Each such element should carry both an
        <att>xml:lang</att> and a <att>versionDate</att> attribute to
        indicate the language used and the date on which the
        translated text was last checked against its source.</p>
        <xi:include href="../../Specs/att.translatable.xml" />
      <p>The <gi
        >equiv</gi> element is used to document equivalencies between the concept represented by this
        object and the same concept as described in other schemes or ontologies. The <att
        >uri</att> attribute
        is used to supply a pointer to some location where such external concepts are defined. For example, to
        indicate that the TEI <gi
        >death</gi> element corresponds to the concept defined by the CIDOC CRM
        category E69, the declaration for the former might begin as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-jz"
          source="#UND"
        >
          <elementSpec module="namesdates" ident="death">
            <equiv name="E69" uri="http://cidoc.ics.forth.gr/" />
            <desc><!--... --></desc>
          </elementSpec>
        </egXML>
      </p>
      <p>The <gi
        >equiv</gi> element may also be used to map newly-defined elements onto existing constructs in
        the TEI, using the <att>filter</att> and <att
        >name</att> attributes to point to an implementation of
        the mapping. This is useful when a TEI customization (see <ptr
          target="#MD"
        />) defines
          <soCalled
        >shortcuts</soCalled> for convenience of data entry or markup readability. For example,
        suppose that in some TEI customization an element <gi
          scheme="imaginary"
        >bo</gi> has been defined
        which is conceptually equivalent to the standard markup construct <tag
        >hi rend='bold'</tag>. The
        following declarations would additionally indicate that instances of the <gi
          scheme="imaginary"
        >bo</gi> element can be converted to canonical TEI by obtaining a filter from the URI specified, and
        running the procedure with the name <ident>bold</ident>. The <att
        >mimeType</att> attribute specifies
        the language (in this case XSL) in which the filter is written:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-mf"
        >
          <elementSpec ident="bo" ns="http://www.example.com/ns/nonTEI">
            <equiv
              filter="http://www.example.com/equiv-filter.xsl"
              mimeType="text/xsl"
              name="bold"
            />
            <gloss>bold</gloss>
            <desc
            >contains a sequence of characters rendered in a bold face.</desc>
            <!-- ... -->
          </elementSpec>
        </egXML>
      </p>
      <p>The <gi
        >altIdent</gi> element is used to provide an alternative name for an object, for example using
        a different natural language. Thus, the following might be used to indicate that the <gi
        >abbr</gi>
        element should be identified using the German word <foreign
        >Abkürzung</foreign>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-aq"
          xml:lang="de"
        ><elementSpec ident="abbr" mode="change">
            <altIdent xml:lang="de">Abkürzung</altIdent>
            <!--...--></elementSpec></egXML>
         In the same way, the following specification for the <gi
        >graphic</gi> element indicates that the
        attribute <att
        >url</att> may also be referred to using the alternate identifier <ident
        >href</ident>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ic"
          xml:lang="und"
        ><elementSpec ident="graphic" mode="change">
            <attList>
              <attDef mode="change" ident="url">
                <altIdent>href</altIdent>
              </attDef>
              <!-- ... -->
            </attList>
          </elementSpec>
        </egXML>
      </p>
      <p>By default, the <gi
        >altIdent</gi> of a component is identical to the value of its <att
        >ident</att>
        attribute.</p>
      <p>The <gi
        >remarks</gi> element contains any additional commentary about how the item concerned may be
        used, details of implementation-related issues, suggestions for other ways of treating related
        information etc., as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-su"
        ><elementSpec module="core" ident="foreign">
            <!--... -->
            <remarks>
              <p
              >This element is intended for use only where no other element is available to mark the phrase
                or words concerned. The global <att
                >xml:lang</att> attribute should be used in preference to
                this element where it is intended to mark the language of the whole of some text element.</p>
              <p>The <gi
                >distinct</gi> element may be used to identify phrases belonging to sublanguages or
                registers not generally regarded as true languages.</p>
            </remarks>
            <!--... -->
          </elementSpec></egXML>
      </p>
      <p
      > A specification element will usually conclude with a list of references, each tagged using the
        standard <gi>ptr</gi> element, and grouped together into a <gi
        >listRef</gi> element: in the case of
        the <gi>foreign</gi> element discussed above, the list is as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-wm"
          xml:lang="und"
          source="#UND"
        >
          <listRef>
            <ptr target="#COHQHF" />
          </listRef>
        </egXML>
         where the value <val
        >COHQF</val> is the identifier of the section in these Guidelines where this
        element is fully documented.</p>
    </div>
    <div type="div4" xml:id="TDeg">
      <head>Exemplification of Components</head>
      <p>
        <specList>
          <specDesc key="exemplum" />
          <specDesc key="eg" />
          <specDesc key="egXML" atts="valid source" />
        </specList>
      </p>
      <p>The <gi
        >exemplum</gi> element is used to combine a single illustrative example with an optional
        paragraph of commentary following or preceding it. The illustrative example itself may be marked up
        using either the <gi>eg</gi> or the <gi>egXML</gi> element.</p>
      <p>The <att
        >source</att> attribute may be used on either element to indicate the source from which an
        example is taken, typically by means of a pointer to an entry in an associated bibliography, as in the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDeg-egXML-bv"
          xml:lang="fr"
        >
  &lt;exemplum versionDate="2008-04-06" xml:lang="fr"&gt;
  &lt;p&gt;L'element &lt;gi&gt;foreign&lt;/gi&gt; s'applique également aux termes considerés étrangers.&lt;/p&gt;
    &lt;egXML xmlns="http://www.tei-c.org/ns/Examples" source="#fr-ex-Queneau_Journ"&gt;
      &lt;p&gt;Pendant ce temps-là, dans le bureau du rez- de-chaussée, les secrétaires faisaient du
        &lt;foreign xml:lang="en"&gt;hulla-hoop&lt;/foreign&gt;.&lt;/p&gt;
    &lt;/egXML&gt;
  &lt;/exemplum&gt;
</egXML>
      </p>
      <p>When, as here, an example contains valid XML markup, the <gi
        >egXML</gi> element should be used. In
        such a case, it will clearly be necessary to distinguish the markup within the example from the markup
        of the document itself. In an XML environment, this is easily done by using a different name space for
        the content of the <gi>egXML</gi> element. For example:
        <eg
          xml:space="preserve"
        ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This <term>recursion</term> is 
  giving me a headache.</egXML></p>]]></eg></p>
      <p>Alternatively, the XML tagging within an example may be <soCalled
        >escaped</soCalled>, either by using
        entity references to represent the opening angle bracket, or by wrapping the whole example in a CDATA
        marked section: <eg
          xml:space="preserve"
        ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This &lt;term&gt;recursion&lt;/term&gt; is 
  giving me a headache.</egXML></p>]]></eg> or, equivalently:
        <eg
          xml:space="preserve"
        ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
  This <term>recursion</term> is 
  giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
        However, escaping the markup in this way will make it impossible to validate, and should therefore
        generally be avoided.</p>
      <p
      >If the XML contained in an example is not well-formed then it must either be enclosed in a CDATA
        marked section, or <soCalled
        >escaped</soCalled> as above: this applies whether the <gi>eg</gi> or
          <gi>egXML</gi> is used. The <att>valid</att> attribute on <gi
        >egXML</gi> may be used to indicate the
        XML validity of the example with respect to some schema, as being valid, invalid, or feasibly valid.</p>
      <p>The <gi
        >egXML</gi> element should not be used to tag non-XML examples: the general purpose
          <gi>eg</gi> or <gi
        >q</gi> elements should be used for such purposes.</p>
    </div>
    <div type="div4" xml:id="TDcrystalsCEcl">
      <head>Classification of Components</head>
      <p>In the TEI scheme elements are assigned to one or more <term
        >classes</term>, which may themselves
        have subclasses. The following elements are used to indicate class membership: <specList
        >
          <specDesc key="classes" />
          <specDesc key="memberOf" atts="key" />
        </specList>
      </p>
      <p>The <gi>classes</gi> element appears within either the <gi
        >elementSpec</gi> or <gi>classSpec</gi>
        element. It specifies the classes of which the element or class concerned is a member by means of one
        or more <gi
        >memberOf</gi> child elements. Each such element references a class by means of its
          <att>key</att> attribute. Classes themselves are defined by the <gi
        >classSpec</gi> element described
        in section <ptr target="#TDCLA" /> below.</p>
      <p>For example, to show that the element <gi
        >gi</gi> is a member of the class <ident
          type="class"
        >model.phrase.xml</ident>, the <gi
        >elementSpec</gi> which documents this element contains the
        following <gi>classes</gi> element:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEcl-egXML-tu"
          xml:lang="und"
          source="#UND"
        ><classes>
            <memberOf key="model.phrase.xml" />
          </classes>
        </egXML>
      </p>
      <specGrp xml:id="TDSG4" n="Common specification elements">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/remarks.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/listRef.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/exemplum.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/classes.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/memberOf.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/equiv.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/altIdent.xml"
        />
      </specGrp>
    </div>
  </div>
  <div type="div3" xml:id="TDTAG">
    <head>Element Specifications</head>
    <p>The <gi>elementSpec</gi> element is used to document an element
    type, together with its associated attributes. In addition to the
    elements listed above, it may contain the following subcomponents:
    <specList>
        <specDesc key="content" atts="autoPrefix" />
        <specDesc key="constraintSpec" atts="scheme" />
        <specDesc key="attList" atts="org" />
        <specDesc key="model" atts="behaviour" />
      </specList>
    </p>
    <p>These subcomponents are discussed in the following sections.</p>
    <div xml:id="DEFCON">
      <head>Defining Content Models</head>
      <p>As described in <ptr target="#SG132" /> and <ptr
          target="#SG143"
        />, the <term>content</term> of the element being
      defined — that is, what elements are allowed inside it, and in
      what order they are permitted — is described by its
      <term>content model</term>. The content model is defined by the
      <gi>content</gi> child of <gi>elementSpec</gi>. There are three
      distinctly different ways of specifying a content model:
      <list rend="bulleted">
        <item>The content model can be described using TEI elements
        defined by this chapter, as discussed in <ptr
              target="#DEFCONTEI"
            /> immediately below. Two such TEI elements
        that may be used to define a content model are
        <gi>dataRef</gi> and <gi>valList</gi>. But because these are
        most often used to define attribute values, they are discussed
        separately near the beginning and towards the end of <ptr
              target="#TDATTvs"
            />, respectively.</item>
        <item>Alternatively, and primarily for backwards
        compatibility, the content model may be expressed using a
        RELAX NG pattern. This is discussed in <ptr
              target="#TDTAGCONT"
            />, below.</item>
        <item>Lastly, content models may be expressed using a schema
        language other than TEI or RELAX NG, but no further
        recommendations on doing so are provided by these
        Guidelines.</item>
      </list></p>
      <div xml:id="DEFCONTEI">
        <head>Defining Content Models: TEI</head>
        <p>In the simplest case, the content model of an element may
        be expressed using a single <gi>empty</gi> element as the only
        child of <gi>content</gi>. This describes the element being
        defined as <term>empty</term>, meaning a valid instance of
        said element can not have any content.<note place="bottom">It
        would still be allowed to contain comments or processing
        instructions, as these are not considered part of the content
        model.</note>
        <specList>
          <specDesc key="empty" />
        </specList>
      </p>
      <p>More commonly, one or more of the following elements are used
      to define a content model:
      <specList>
        <specDesc key="elementRef" />
        <specDesc key="anyElement" />
        <specDesc key="classRef" />
        <specDesc key="macroRef" />
      </specList>
      </p>
      <p>An <gi>elementRef</gi> provides the name of an element which
      may appear at a certain point in a content model. An
      <gi>anyElement</gi> also asserts that an element may appear at a
      certain point in a content model, but rather than providing the
      name of a particular element type that may appear, any element
      regardless of its name may appear (and may have any attributes).
      A <gi>classRef</gi> provides the name of a model class, members
      of which may appear at a certain point in content model.<note
            place="bottom"
          >The <gi>classRef</gi> element may be used to
      refer to attribute classes, but this should not be done within a
      <gi>content</gi>.</note> A <gi>macroRef</gi> provides the name
      of a predefined macro, the expansion of which is to be inserted
      at a certain point in a content model.</p>
      <p>These three elements are all members of an attribute class
      which provides attributes that further modify their significance
      as follows:
      <specList>
        <specDesc key="att.repeatable" atts="minOccurs maxOccurs" />
      </specList>
      </p>
      <p>Additionally, three wrapper elements are provided to indicate
      whether the components listed as their children form a sequence,
      an alternation, or are interleaved:
      <specList>
        <specDesc key="sequence" />
        <specDesc key="alternate" />
        <specDesc key="interleave" />
      </specList>
      Note, however, that current ODD processing software will
      not be able to convert a content model that uses <gi>interleave</gi>
      to a DTD. These <title>Guidelines</title> recommend against
      using <gi>interleave</gi> when generating XSD schemas, as not
      all cases of interleave can be expressed in XSD (especially
      those that are likely to be the most useful).</p>
      <p>These three wrapper elements are also members of <ident
            type="class"
          >att.repeatable</ident>. References listed as
      children of <gi>sequence</gi> must appear in the order and
      cardinality specified whereas references listed as children
      of <gi>interleave</gi> may appear in any order. Only one of the 
      references listed as children of <gi
          >alternate</gi> may appear, although the
      cardinality of the <gi>alternate</gi> itself applies. Thus the
      following fanciful content model permits either any number of
      <gi>ptr</gi> elements (except zero) or any number of
      <gi>ref</gi> elements (except zero); at least one element must
      be present, but having both a <gi>ptr</gi> and a <gi>ref</gi> would be
      invalid.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-hd"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <elementRef key="ptr" minOccurs="1" maxOccurs="unbounded" />
            <elementRef key="ref" minOccurs="1" maxOccurs="unbounded" />
          </alternate>
        </content>
      </egXML>
      However, the following content model permits any number of
      either <gi>ptr</gi> or <gi>ref</gi> elements (except zero); one
      element must be present, and having both <gi>ptr</gi> elements
      and <gi>ref</gi> elements (even intermixed) would be valid.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-em"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate minOccurs="1" maxOccurs="unbounded">
            <elementRef key="ptr" />
            <elementRef key="ref" />
          </alternate>
        </content>
      </egXML>
      </p>
      <p>The <gi>sequence</gi>, <gi>alternate</gi>, and <gi>interleave</gi>
      elements may be used in combination with great expressive power. For example, in
      the following example, which might be imagined as a clean
      replacement for the content of the <gi>choice</gi> element, one
      and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or
      <gi>abbr</gi> and <gi>expan</gi> is allowed, in each case only
      in the order specified.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <sequence>
              <elementRef key="sic" />
              <elementRef key="corr" />
            </sequence>
            <sequence>
              <elementRef key="orig" />
              <elementRef key="reg" />
            </sequence>
            <sequence>
              <elementRef key="abbr" />
              <elementRef key="expan" />
            </sequence>
          </alternate>
        </content>
      </egXML>
      In the above example, the alternation of element pairs must be
      encoded in the order specified (for example, <gi>sic</gi> and then
      <gi>corr</gi>). In the next example, which also might be
      imagined as a clean replacement for the content of the
      <gi>choice</gi> element, this restriction is removed. That is,
      one and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or <gi>abbr</gi>
      and <gi>expan</gi> is allowed, but in each case the members
      of the pair may occur in either order.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <interleave>
              <elementRef key="sic" />
              <elementRef key="corr" />
            </interleave>
            <interleave>
              <elementRef key="orig" />
              <elementRef key="reg" />
            </interleave>
            <interleave>
              <elementRef key="abbr" />
              <elementRef key="expan" />
            </interleave>
          </alternate>
        </content>
      </egXML>
      </p>
      <p>This next example, which might be imagined as a
      clean replacement for the content of the <gi>person</gi>
      element, declares that the element must contain one
      <gi>persName</gi> element, either both <gi>birth</gi> and
      <gi>death</gi> elements (in that order) or a single
      <gi>floruit</gi> element, and one <gi>note</gi> element in any
      order:
        <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE"
          >
          <content>
            <interleave>
              <elementRef key="persName" />
              <alternate minOccurs="0" maxOccurs="1">
                <sequence>
                  <elementRef key="birth" />
                  <elementRef key="death" />
                </sequence>
                <elementRef key="floruit" />
              </alternate>
              <elementRef key="note" />
            </interleave>
          </content>
        </egXML>
      In the following example, which might be imagined as a clean
      replacement for the content of the <gi>address</gi> element, the
      encoder is given a choice of either:
      <list>
        <item>a single <gi>street</gi> followed by a single
        <gi>placeName</gi> followed by a single <gi>postCode</gi>
        followed by an optional <gi>country</gi>, or</item>
        <item>2, 3, or 4
        <gi>addrLine</gi> elements.</item>
      </list>
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-lm"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <sequence>
              <elementRef key="street" />
              <elementRef key="placeName" />
              <elementRef key="postCode" />
              <elementRef key="country" minOccurs="0" maxOccurs="1" />
            </sequence>
            <elementRef key="addrLine" minOccurs="2" maxOccurs="4" />
          </alternate>
        </content>
      </egXML>
      </p>
      <p>In addition to expressing where certain elements, members of
      a class of elements, or constructs matching a predefined macro
      may occur inside an element, a content model may permit a string
      of zero or more Unicode characters to occur at a certain point
      in the content model. This is indicated by supplying the element
      <gi>textNode</gi> within the <gi>content</gi> element.
      <specList>
        <specDesc key="textNode" />
      </specList>
      If nothing but a <gi>textNode</gi> element is present inside a
      <gi>content</gi> element, valid instances of the element being
      defined may contain a sequence of zero or more Unicode
      characters, but may not contain any elements.<note
            place="bottom"
          >This content model is not used very often in the
      TEI scheme. Because only Unicode characters are permitted, there
      is no way to record characters that are not (yet) represented in
      Unicode. Thus in TEI instead of <gi>textNode</gi> we often use a
      reference to <ident type="macro">macro.xtext</ident> which
      permits both Unicode characters and the <gi>g</gi>
      element.</note></p>
    </div>
    <div xml:id="TDTAGCONT">
      <head>Defining Content Models: RELAX NG</head>
      <p>Element content models may also be defined using RELAX NG
      patterns. Here is a very simple example
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-sj"
            xml:lang="und"
            source="#UND"
          ><content>
        <rng:text />
      </content>
      </egXML>
      The element within whose specification element this
      <gi>content</gi> element appears will have a content model which
      is expressed in RELAX NG as <code>text</code>, using the RELAX
      NG namespace. This model will be copied unchanged to the output
      when RELAX NG schemas are being generated. When an XML DTD is
      being generated, an equivalent declaration (in this case
      <code>(#PCDATA)</code>) will be output.</p>
      <p>Here is a more complex example:
        <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-qx"
            xml:lang="und"
            source="#UND"
          ><content>
            <rng:group>
              <rng:ref name="fileDesc" />
              <rng:zeroOrMore>
                <rng:ref name="model.teiHeaderPart" />
              </rng:zeroOrMore>
              <rng:optional>
                <rng:ref name="revisionDesc" />
              </rng:optional>
            </rng:group>
          </content>
        </egXML>
         This is the content model for the <gi
          >teiHeader</gi> element, expressed in the RELAX NG syntax, which
        again is copied unchanged to the output during schema generation. The equivalent DTD notation
        generated from this is <code
          >(fileDesc, (%model.teiHeaderPart;)*, revisionDesc?)</code>.</p>
      <p
        >The RELAX NG language does not formally distinguish element names, attribute names, class names, or
        macro names: all names are patterns which are handled in the same way, as the above example shows.
        Within the TEI scheme, however, different naming conventions are used to distinguish amongst the
        objects being named. Unqualified names (<code>fileDesc</code>, <code
          >revisionDesc</code>) are always
        element names. Names prefixed with <code>model.</code> or <code
          >att.</code> (e.g. <ident
            type="class"
          >model.teiHeaderPart</ident> and <ident
            type="class"
          >att.typed</ident>) are always class names. In
        DTD language, classes are represented by parameter entities (<code
          >%model.teiHeaderPart;</code> in the
        above example); see further <ptr target="#ST" />.</p>
      <p
        >The RELAX NG pattern names generated by an ODD processor by default include a special prefix, the
        default value for which is set using the <att
          >prefix</att> attribute on <gi>schemaSpec</gi>.
        <!--or
<gi>moduleSpec</gi> as appropriate. --> The purpose of this is to ensure that the pattern name
        generated is uniquely identified as belonging to a particular schema, and thus avoid name clashes. For
        example, in a RELAX NG schema combining the TEI element <gi
          >ident</gi> with another element called
          <gi
          >ident</gi> from some other vocabulary, the former will be defined by a pattern called
          <code>TEI_ident</code> rather than simply <code
          >ident</code>. Most of the time, this behaviour is
        entirely transparent to the user; the one occasion when it is not will be where a content model
        (expressed using RELAX NG syntax) needs explicitly to reference either the TEI <gi
          >ident</gi> or the
        other one. In such a situation, the <att
          >autoPrefix</att> attribute on <gi>content</gi> may be used.
        For example, suppose that we wish to define a content model for <gi
          >term</gi> which permits either a
        TEI <gi>ident</gi> or the <gi
          >ident</gi> defined by some other vocabulary. A suitable content model
        would be generated from the following <gi>content</gi> element:
        <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-ww"
            xml:lang="und"
            source="#UND"
          ><content autoPrefix="false">
            <rng:choice>
              <rng:ref name="TEI_ident" />
              <rng:ref name="ident" />
            </rng:choice></content>
        </egXML>
      </p>
    </div>
    </div>
    <div xml:id="TDTAGCONS">
      <head>Additional Constraints</head>
      <p>In addition to the <gi>content</gi> element, a set of general <gi
        >constraintSpec</gi> elements can be
        used to express rules about the validity of an element. Like some other specification elements, they
        are identifiable (using the <att
        >ident</att> attribute) in order that a TEI customization may
        override, delete, or change them individually. Each <gi
        >constraintSpec</gi> can be expressed in any
        notation which is found useful; the notation used must be recorded using the <att
        >scheme</att>
        attribute.</p>
      <p>Schematron is an ISO standard (<ref
          target="#ISO-19757-3"
        >ISO/IEC 19757-3:2006</ref>) that defines a
        simple XML vocabulary for an <soCalled
        >assertion language</soCalled> which provides a powerful way of
        expressing constraints on the content of any XML document in addition to those provided by other
        schema languages. Such constraints can be embedded within a TEI schema specification — including
        a TEI customization specification — using the methods exemplified in this chapter.<note
          place="bottom"
        >Indeed, these <title
          >Guidelines</title> themselves include many additional constraints
        which are expressed in the ISO Schematron language using this mechanism. A conformant TEI document
        should respect these constraints, although automatic validation of them may not be possible for all
        processors.</note>
        An ODD processor will typically process any <gi
        >constraintSpec</gi> elements in a TEI
        specification whose <att
        >scheme</att> attribute indicates that they are expressed in Schematron to
        create an ISO Schematron schema which may be used to validate document instances. The ISO Schematron
        schema may be a free-standing document, or may be embedded in the RELAX NG schema output of the ODD
        processor.</p>
      <p
      >Constraints are generally used to model local rules which may be outside the scope of the target
        schema language. For example, in earlier versions of these Guidelines several constraints on the usage
        of the attributes of the TEI element <gi
        >relation</gi> were expressed informally as follows: <q>only
          one of the attributes <att>active</att> and <att
          >mutual</att> may be supplied; the attribute
          <att>passive</att> may be supplied only if the attribute <att
          >active</att> is supplied.</q>. In the
        current version of the Guidelines, constraint specifications expressed as Schematron rules have been
        added, as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ah"
        >
          <constraintSpec ident="ref-or-key-or-name" scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:assert
                  test="@ref or @key or @name"
                >One of the attributes @name, @ref, or @key must be supplied.</sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec ident="active-mutual" scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report
                  test="@active and @mutual"
                >Only one of the attributes @active and @mutual may be supplied.</sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec ident="active-passive" scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report
                  test="@passive and not(@active)"
                >the attribute @passive may be supplied only if the attribute @active is supplied.</sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>Note that the <q>tei:</q> prefix needs to be bound to the TEI
      namespace using the Schematron language <gi
          scheme="Schematron"
        >ns</gi> element. This can be done using the
      <gi>constraintDecl</gi> element, which may appear in either the
      <gi>encodingDesc</gi> or <gi>schemaSpec</gi> element. A
      <gi>constraintDecl</gi> contains declarations specific to all
      the <gi>constraintSpec</gi> elements in the current TEI document
      whose <att>scheme</att> matches that of the
      <gi>constraintDecl</gi>.
        <egXML xmlns="http://www.tei-c.org/ns/Examples" source="#NONE">
          <constraintDecl scheme="schematron" queryBinding="xslt3">
            <sch:ns prefix="tei" uri="http://www.tei-c.org/ns/1.0" />
            <sch:ns prefix="xi" uri="http://www.w3.org/2001/XInclude" />
            <sch:let
              name="edition"
              value="substring-before( /*/tei:teiHeader//tei:editionStmt/tei:edition/@n, '.')"
            />
            <sch:let
              name="uses_old_encoding"
              value="$edition cast as xs:integer lt 3"
            />
          </constraintDecl>
        </egXML>
      In this example the Schematron query language binding is set (to
      <val>xslt3</val>) for use by a Schematron processor, two
      namespace prefixes are bound to namespace URIs for later use within
      <gi>constraint</gi> elements, and the
      <code>$uses_old_encoding</code> variable is set (to either
      <code>true()</code> or <code>false()</code>) so that Schematron
      assertions elsewhere in the TEI document can easily test whether
      the edition number of the document being checked is 3 or more. (Presumably
      in this project there are minor encoding differences between the older
      and newer editions which do not merit an entirely different
      schema, but do merit the occasional different constraint.)</p>
      <p>The following two examples are written presuming that the
      <gi>constraintDecl</gi> above is in force, that is that the
      Schematron processor will use an <val>xslt3</val> binding, that
      <q>tei:</q> is bound to the TEI namespace, that <q>xi:</q> is
      bound to the XInclude namespace, and that the variable
      <code>$uses_old_encoding</code> is defined as a boolean. The
      first example models the constraint that a TEI <gi>div</gi> must
      contain either no subdivisions or at least two of them, with the
      added complication that larger subdivisions are provided as
      separate <name>sect<emph>NN</emph>.xml</name> files read in
      using XInclude:
        <egXML xmlns="http://www.tei-c.org/ns/Examples">
          <constraintSpec ident="subclauses" scheme="schematron">
            <constraint>
              <sch:rule context="tei:div">
                <sch:report
                  test="count( tei:div | xi:include[ contains( @href, 'sect') ] ) eq 1"
                >If it contains any
                subdivisions, a division must contain at least two of them.</sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      The second example demonstrates that Schematron rules are also useful
      where an application needs to enforce rules on attribute values,
      in this case checking that various types of <gi>title</gi> are provided
      in the TEI header:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ew"
        >
          <constraintSpec ident="introtitle" scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader">
                <sch:assert
                  test="tei:fileDesc/tei:titleStmt/tei:title[@type='introductory']"
                >
                  An introductory component of the title is expected.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
          <constraintSpec ident="maintitle" scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader[ $uses_old_encoding ]">
                <sch:assert
                  test="tei:fileDesc/tei:titleStmt/tei:title[@type eq 'main']"
                >
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
              <sch:rule context="tei:teiHeader[ not( $uses_old_encoding ) ]">
                <sch:assert
                  test="tei:fileDesc/tei:titleStmt/tei:title[ not( @type eq 'sub' ) ]"
                >
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p
      >As a further example, Schematron may be used to enforce rules applicable to a TEI document which is
        going to be rendered into accessible HTML, for example to check that some sort of content is available
        from which the <att scheme="HTML">alt</att> attribute of an HTML <gi
          scheme="HTML"
        >img</gi> can be
        created:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-wn"
        >
          <constraintSpec ident="alt" scheme="schematron">
            <constraint>
              <sch:pattern id="altTags">
                <sch:rule context="tei:figure">
                  <sch:assert test="tei:figDesc or tei:head">
                    You should provide information in a &lt;figure> from
                    which we can construct an @alt attribute in HTML.
                  </sch:assert>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
         Schematron rules can also be used to enforce other HTML accessibility rules about tables; note here
        the use of a report and an assertion within one pattern:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ym"
        >
          <constraintSpec ident="tables" scheme="schematron">
            <constraint>
              <sch:pattern id="Tables">
                <sch:rule context="tei:table">
                  <sch:assert
                    test="tei:head"
                  >A &lt;table&gt; should have a caption, using a &lt;head&gt; element.</sch:assert>
                  <sch:report
                    test="parent::tei:body"
                  >Do not use tables to lay out the document body.</sch:report>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>Constraints can be expressed using any convenient language.
      The following example uses a pattern matching language called
      SPITBOL to express the requirement that title and author should
      be different. 
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-gy"
        >
          <constraintSpec ident="title_ne_author" scheme="SPITBOL">
            <constraint
            > (output = leq(title,author) "title and author cannot be the same") </constraint>
          </constraintSpec>
        </egXML>
        Note that the value of <att>scheme</att> is
        <val>SPITBOL</val>. In order to properly constrain and
        document the values of <att>scheme</att> used in their
        customization file, a project may wish to create a
        customization that (among other things) adds and explains this
        value for use in validating their customization file. Thus
        using schemes other than those provided for by the TEI
        (currently only <val>schematron</val>) may require somewhat
        more effort when creating a customization file. Such private
        schemes will generally be even more problematic on
        implementation of the constraints themselves, as it may
        require significant programming work. The TEI only provides
        this capability for the suggested value
        (<val>schematron</val>).</p>
    </div>
    <div type="div3" xml:id="TDATT">
      <head>Attribute List Specification</head>
      <p>The <gi
        >attList</gi> element is used to document information about a collection of attributes, either
        within an <gi>elementSpec</gi>, or within a <gi
        >classSpec</gi>. An attribute list can be organized
        either as a group of attribute definitions, all of which are understood to be available, or as a
        choice of attribute definitions, of which only one is understood to be available. An attribute list
        may thus contain nested attribute lists.</p>
      <p>The attribute <att>org</att> is used to indicate whether its child <gi
        >attDef</gi> elements are all
        to be made available, or whether only one of them may be used. For example, the attribute list for the
        element <gi
        >moduleRef</gi> contains a nested attribute list to indicate that either the
          <att>include</att> or the <att
        >except</att> attribute may be supplied, but not both:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDATT-egXML-op"
          xml:lang="und"
          valid="feasible"
          source="#UND"
        ><attList>
            <!-- other attribute definitions here -->
            <attList org="choice">
              <attDef ident="include">
                <!-- definition for the include attribute -->
              </attDef>
              <attDef ident="except">
                <!-- definition for the except attribute -->
              </attDef>
            </attList>
          </attList>
        </egXML>
      </p>
      <p>The <gi
        >attDef</gi> element is used to document a single attribute, using an appropriate selection
        from the common elements already mentioned and the following <!--which are specific to attributes-->: <specList
        >
          <specDesc key="attDef" atts="usage" />
          <specDesc key="datatype" atts="minOccurs maxOccurs" />
          <specDesc key="dataRef" />
          <specDesc key="defaultVal" />
          <specDesc key="valDesc" />
          <specDesc key="valList" />
          <specDesc key="valItem" />
        </specList>
      </p>
      <p>The <gi>attList</gi> within an <gi
        >elementSpec</gi> is used to specify only the attributes which are
        specific to that particular element. Instances of the element may carry other attributes which are
        declared by the classes of which the element is a member. These extra attributes, which are shared by
        other elements, or by all elements, are specified by an <gi
        >attList</gi> contained within a
          <gi>classSpec</gi> element, as described in section <ptr
          target="#TDCLA"
        /> below.</p>
      <div type="div4" xml:id="TD-datatypes">
        <head>Datatypes</head>
        <p>The <soCalled
          >datatype</soCalled> (i.e. the kind of value) for an attribute may be specified using
          the elements <gi>datatype</gi> and <gi
          >dataRef</gi>. A datatype may be defined in any of the
          following three ways: <list>
            <item
            >by reference to an existing TEI datatype definition, itself defined by a <gi
              >dataSpec</gi>;</item>
            <item>by use of its name in <ref target="#XSD2">XML Schema
            Part 2: Datatypes Second Edition</ref>, the widely used
            datatype library maintained by the W3C as part of
            the definition of its schema language;</item>
            <item
            >by referencing its URI within some other datatype library.</item>
          </list> The TEI defines a number of datatypes, each with an identifier beginning
            <code
          >teidata.</code>, which are used in preference to the datatypes available natively from a
          target schema such as RELAX NG or W3C Schema since the facilities provided by different schema
          languages vary so widely. The TEI datatypes available are described in section <ptr
            target="#DTYPES"
          /> above. Note that each is, of necessity, mapped eventually to an externally defined datatype such
          as W3C Schema's <ident>text</ident> or <ident
          >name</ident>, possibly combined to give more
          expressivity, or constrained to a particular defined usage.</p>
        <p>It is possible to reference a W3C schema datatype directly using <att
          >name</att>. In this case, 
          the child <gi>dataFacet</gi> can be used instead of <att
          >restriction</att> to set W3C schema compliant 
          restrictions on the datatype. A <gi
          >dataFacet</gi> is particularly useful for restrictions that can be difficult to impose and to read as a 
          regular expression pattern. 
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-wq"
            source="#UND"
          ><dataRef name="decimal">
            <dataFacet name="maxInclusive" value="360.0" />
            <dataFacet name="minInclusive" value="-360.0" />
            </dataRef></egXML>   
        Note that restrictions are either expressed with <att
          >restriction</att> or <gi>dataFacet</gi>, never both.</p>
        <p>A datatype may be used to constrain the textual content of
        an element, rather than the value of an attribute. But because
        they are intended for use in defining ranges of attribute
        values, datatypes may not contain elements or attributes.</p>
        <p>The attributes <att>minOccurs</att> and
        <att>maxOccurs</att> are available for the case where an
        attribute may take more than one value of the type
        specified. For example, the <att>columns</att> attribute of
        the <gi>layout</gi> element can have one or two non-negative
        integers as its value:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-vm"
          >
            <attDef ident="columns">
              <gloss xml:lang="en" versionDate="2007-06-12">columns</gloss>
              <desc
                versionDate="2005-01-14"
                xml:lang="en"
              >specifies the number of columns per page</desc>
              <datatype minOccurs="1" maxOccurs="2">
                <dataRef key="teidata.count" />
              </datatype>
              <remarks xml:lang="en" versionDate="2017-07-09">
                <p>If a single number is given, all pages referenced
                have this number of columns. If two numbers are given,
                the number of columns per page varies between the
                values supplied. Where <att>columns</att> is omitted
                the number is assumed to be <val>1</val>.</p>
              </remarks>
            </attDef>
          </egXML>
           indicating that the <att
          >target</att> attribute may take any number of values, each being of the
          same datatype, namely the TEI data specification <ident
          >teidata.pointer</ident>. As is usual in XML,
          multiple values for a single attribute are separated by one or more white space characters. Hence,
          values such as <code>#a #b #c</code> or <code
          ><![CDATA[http://example.org
            http://www.tei-c.org/index.xml]]></code> may be supplied.
          <!-- add discussion of string vs multiple tokens? -->
        </p>
      </div>
      <div type="div4" xml:id="TDATTvs">
        <head>Value Specification</head>
        <p>The <gi
          >valDesc</gi> element may be used to describe constraints on data content in an informal
          way: for example
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-hn"
          ><valDesc>must point to another <gi>align</gi>
              element logically preceding this one.</valDesc></egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-yt"
          ><valDesc>Values should be Library of Congress
              subject headings.</valDesc></egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-dn"
          ><valDesc>A bookseller's surname, taken from the list
              in <title>Pollard and Redgrave</title></valDesc></egXML>
        </p>
        <p
        >Constraints expressed in this way are purely documentary; to enforce them, the
            <gi>constraintSpec</gi> element described in section <ptr
            target="#TDTAGCONS"
          /> must be used. For
          example, to specify that an imaginary attribute <att
            scheme="imaginary"
          >ageAtDeath</att> must take
          positive integer values less than 150, the datatype <ident
            type="datatype"
          >teidata.numeric</ident>
          might be used in combination with a <gi
          >constraintSpec</gi> such as the following:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-ua"
          >
            <attDef ident="ageAtDeath">
              <desc>age in years at death</desc>
              <datatype><dataRef key="teidata.count" /></datatype>
              <constraintSpec ident="lessThan150" scheme="schematron">
                <constraint>
                  <sch:rule context="@ageAtDeath">
                    <sch:assert
                      test=". le 150"
                    >Age at death must be an integer less than 150.</sch:assert>
                  </sch:rule>
                </constraint>
              </constraintSpec>
            </attDef>
          </egXML>
        </p>
        <p>The elements <gi>altIdent</gi>, <gi>equiv</gi>, <gi
          >gloss</gi> and <gi>desc</gi> may all be used in
          the same way as they are elsewhere to describe fully the meaning of a coded value, as in the
          following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-do"
          >
            <valItem ident="dub">
              <altIdent xml:lang="fr">dou</altIdent>
              <equiv name="unknown" />
              <gloss>dubious</gloss>
              <desc
              >used when the application of this element is doubtful or uncertain</desc>
            </valItem>
          </egXML>
        </p>
        <p
        >Where all the possible values for an attribute can be enumerated, the datatype
            <ident
          >teidata.enumerated</ident> should be used, together with a <gi
          >valList</gi> element
          specifying the values and their significance, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-iy"
          ><valList type="closed">
              <valItem ident="req"><gloss>required</gloss></valItem>
              <valItem ident="rec"><gloss>recommended</gloss></valItem>
              <valItem ident="opt"><gloss>optional</gloss></valItem>
            </valList>
          </egXML>
           Note the use of the <gi
          >gloss</gi> element here to explain the otherwise less than obvious meaning
          of the codes used for these values. Since this value list specifies that it is of type
            <val
          >closed</val>, only the values enumerated are legal, and an ODD processor will typically
          enforce these constraints in the schema fragment generated.</p>
        <p>The <gi
          >valList</gi> element can also be used to provide illustrative examples of the kinds of
          values expected without listing all of them. In such cases the <att
          >type</att> attribute will have
          the value <val>open</val>, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-bx"
          ><attDef ident="type" usage="opt">
              <desc
                versionDate="2005-01-14"
                xml:lang="en"
              >characterizes the movement, for example as an
                entrance or exit.</desc>
              <desc
                versionDate="2007-12-20"
                xml:lang="ko"
              >예를 들어 입장 또는 퇴장과 같은, 이동의 특성을 기술한다.</desc>
              <datatype>
                <dataRef key="teidata.enumerated" />
              </datatype>
              <valList type="open">
                <valItem ident="entrance">
                  <desc
                    versionDate="2007-06-27"
                    xml:lang="en"
                  >character is entering the stage.</desc>
                  <desc
                    versionDate="2007-12-20"
                    xml:lang="ko"
                  >등장인물이 무대에 등장하고 있다.</desc>
                </valItem>
                <valItem ident="exit">
                  <desc
                    versionDate="2007-06-27"
                    xml:lang="en"
                  >character is exiting the stage.</desc>
                  <desc
                    versionDate="2007-12-20"
                    xml:lang="ko"
                  >등장인물이 무대에서 퇴장하고 있다.</desc>
                </valItem>
                <valItem ident="onStage">
                  <desc
                    versionDate="2007-07-04"
                    xml:lang="en"
                  >character moves on stage</desc>
                  <desc
                    versionDate="2007-12-20"
                    xml:lang="ko"
                  >등장인물이 무대에서 이동한다.</desc>
                </valItem>
              </valList>
            </attDef></egXML>
           The datatype will be <ident
            type="datatype"
          >teidata.enumerated</ident> in either case.</p>
        <p>The <gi>valList</gi> or <gi
          >dataRef</gi> elements may also be used (as a child of the
            <gi
          >content</gi> element) to put constraints on the permitted content of an element, as noted at
            <ptr
            target="#TDTAGCONT"
          />. This use is not however supported by all schema languages, and is
          therefore not recommended if support for non-RELAX NG systems is a consideration.</p>
      </div>
      <!-- removed this section since it adds little to the existing examples, and we are likely to change list/@type values in the near future. removed discussion of alternated attributes also since it would be better done in pure ODD -->
      <!-- div type="div4" xml:id="TDATTex"><head>Examples</head>
<p>The following <gi>attList</gi> demonstrates some of the
possibilities; for more detailed examples, consult the tagged version of
the reference material in these Guidelines.

<egXML xmlns="http://www.tei-c.org/ns/Examples"><attList>
    <attDef ident="type">
      <desc>describes the form of the list.</desc>
      <datatype><rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/></datatype>
      <defaultVal>simple</defaultVal>
      <valList type="semi">
        <valItem ident="ordered">
          <desc>list items are numbered or lettered. </desc>
        </valItem>
        <valItem ident="bulleted">
          <desc>list items are marked with a bullet or other 
                 typographic device. </desc>
        </valItem>
        <valItem ident="simple">
          <desc>list items are not numbered or bulleted.</desc>
        </valItem>
        <valItem ident="gloss">
          <desc>each list item glosses some term or
            concept, which is given by a label element preceding
           the list item.</desc>
        </valItem>
      </valList>
      <remarks>
        <p>The formal syntax of the element declarations allows
        <gi>label</gi> tags to be omitted from lists tagged <tag>list
        type="gloss"</tag>; this is however a semantic error.</p>
      </remarks>
    </attDef>
  </attList> </egXML>
 </p>
<p>In the following example, the <att>org</att> attribute is used to
indicate that instances of the element concerned may bear either a
<att scheme="imaginary">bar</att> attribute or a <att
scheme="imaginary">baz</att> attribute, but not both. The <att
scheme="imaginary">bax</att> attribute is always available: <egXML xml:lang="und"
xmlns="http://www.tei-c.org/ns/Examples"><attList>
<attDef ident="bax">
  <datatype>
    <rng:text/>
  </datatype>
 
</attDef>
<attList org="choice">
<attDef ident="bar">
  <datatype>
    <rng:text/>
  </datatype>

</attDef>
<attDef ident="baz">
  <datatype>
    <rng:text/>
  </datatype>
  
</attDef>
</attList>  
</attList>
</egXML>
</p>
</div-->
    </div>
    <div xml:id="TDPM">
      <head>Processing Models</head>
      <p
      >As far as possible, the TEI defines elements and their attributes in a way which is entirely
        independent of their subsequent processing, since its intention is to maximize the reusability of
        encoded documents and their use in multiple contexts. Nevertheless, it can be very useful to specify
        one or more possible models for such processing, both to clarify the intentions of the encoder, and to
        provide default behaviours for a software engineer to implement when documents conforming to a
        particular TEI customization are processed. To that end, the following elements may be used to
        document one or more <term
        >processing models</term> for a given element. <specList>
          <specDesc key="model" />
          <specDesc key="modelGrp" />
          <specDesc key="modelSequence" />
        </specList>
      </p>
      <p
      >One or more of these elements may appear directly within an element specification to define the
        processing anticipated for that element, more specifically how it should be processed to produce the
        kind of output indicated by the <att
        >output</att> attribute. Where multiple such elements appear
        directly within an <gi
        >elementSpec</gi>, they are understood to document mutually exclusive processing
        models, possibly for different outputs or applicable in different contexts. Alternatively, the
          <gi>modelGrp</gi> element may be used to group alternative <gi
        >model</gi> elements intended for a
        single kind of output. The <gi
        >modelSequence</gi> element is provided for the case where a sequence of
        models is to be processed, functioning as a single unit.</p>
      <p
      >A processing model suggests how a given element may be transformed to produce one or more outputs.
        The model is expressed in terms of <term>behaviours</term> and <term
        >parameters</term>, using
        high-level formatting concepts familiar to software engineers and web designers, such as
          <soCalled>block</soCalled> or <soCalled
        >inline</soCalled>. As such, it has a different purpose from
        existing TEI mechanisms for documenting the appearance of source materials, such as the global
        attributes <att>rend</att>, <att>rendition</att> and <att
        >style</att>, described in sections <ptr target="#HD57-1" /> and <ptr
          target="#COHQW"
        />. It does not necessarily describe anything present in
        the original source, nor does it necessarily represent its original structure or semantics. A
        processing model is a template description, which may be used to simplify the task of producing or
        customizing the stylesheets needed by a formatting engine or any other form of processor.</p>
      <div type="div3" xml:id="TDPMPM">
        <head>The TEI processing model</head>
        <p>The <gi
          >model</gi> element is used to document the processing model intended for a particular
          element in an abstract manner, independently of its implementation in whatever processing language
          is chosen. This is achieved by means of the following attributes and elements: <specList
          >
            <specDesc
              key="model"
              atts="predicate behaviour output useSourceRendition cssClass"
            />
            <specDesc key="outputRendition" atts="scope" />
          </specList> The mandatory <att
          >behaviour</att> attribute defines in broad terms how an element
          should be processed, for example as a block or as an inline element. The optional
            <att
          >predicate</att> attribute may be used to specify a subset of contexts in which this model
          should be applicable: for example, an element might be treated as a block element in some contexts,
          but not in others. The <att
          >output</att> attribute supplies a name for the output for which this
          model is intended, for example for screen display, for a printed reading copy, for a scholarly
          publication, etc. The way in which an element should be rendered is declared independently of its
          behaviour, using either the attribute <att
          >useSourceRendition</att> or the element
            <gi>outputRendition</gi>. These Guidelines recommend that <gi
          >outputRendition</gi> be expressed
          using the W3C Cascading Stylesheet Language (CSS), but other possibilities are not excluded. The
          particular language used may be documented by means of the <gi
          >styleDefDecl</gi> element described
          in <ptr target="#HD57-1a" />. <!-- version? reference ? -->
        </p>
      </div>
      <div type="div3" xml:id="TDPMOR">
        <head>Output Rendition </head>
        <p
        >Here is a simple example of a processing model which might be included in the specification for an
          element such as <gi>hi</gi> or <gi
          >foreign</gi>. The intent is that these elements should be
          presented inline using an italic font.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-xq"
          >
            <model behaviour="inline">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
           If the <gi>rendition</gi> element, or the attributes <att
          >style</att>, <att>rend</att>, or
            <att
          >rendition</att> have already been used in the source document to indicate elements that were
          originally rendered in italic, and we wish simply to follow this in our processing, then there is no
          need to include an <gi
          >outputRendition</gi> element, and the attribute <att
          >useSourceRendition</att>
          could be used as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-su"
            source="#UND"
          >
            <model behaviour="inline" useSourceRendition="true" />
          </egXML>
           Any rendition information present in the source document will be ignored unless the
            <att>useSourceRendition</att> attribute has the value <val
          >true</val>. If that is the case, then
          such information will be combined with any rendition information supplied by the
            <gi
          >outputRendition</gi> element. For example, using CSS, an element which appears in the source
          as follows
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-zu"
          >
            <hi style="font-weight:bold;">this is in bold</hi>
          </egXML>
           would appear in bold and italic if processed by the following model
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-tr"
          >
            <model behaviour="inline" useSourceRendition="true">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
        </p>
      </div>
      <div type="div3" xml:id="TDPMCC">
        <head>CSS Class</head>
        <p
        >In a typical workflow processing TEI documents for display on the web, a system designer will often
          wish to use an externally defined CSS stylesheet. The <att
          >cssClass</att> attribute simplifies the
          task of maintaining compatibility amongst the possibly many applications using such a stylesheet and
          also enables a TEI application to specify the names of classes to be used for particular processing
          models. For example, supposing that the associated CSS stylesheet includes a CSS class called
            <ident
          >labeled-list</ident>, the following processing model might be used to request it be used
          for <gi>list</gi> elements containing a child <gi>label</gi> element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-pr"
            source="#UND"
          >
            <elementSpec ident="list" mode="change">
              <model predicate="label" behaviour="list" cssClass="labeled-list">
                <!-- ... -->
              </model>
            </elementSpec>
          </egXML>
        </p>
        <p
        >In the following example, a table will be formatted using renditional information provided in the
          source if that is available, or by an external stylesheet, using one of the CSS classes specified,
          if it is not:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-zu"
            source="#UND"
          >
            <elementSpec mode="change" ident="table">
              <!-- Preserve original rendition for tables which contain @rendition hints -->
              <model
                predicate=".//row/@rendition or .//cell/@rendition"
                behaviour="table"
                useSourceRendition="true"
              />
              <!-- Use bootstrap for default table styling -->
              <model
                behaviour="table"
                useSourceRendition="true"
                cssClass="table table-hover table-bordered"
              />
            </elementSpec>
          </egXML>
        </p>
        <p
        >As discussed further below, the input data available to a processing model is by default the
          content of the element being processed, together with its child nodes.</p>
        <!--  <p> From a workflow point of view, a web designer would usually prepare external CSS to
          style HTML output. To provide means to specify persistent class names that can be reused
          across models and for both static and dynamic content in a consistent way, a
            <att>cssClass</att> attribute is available on a <gi>model</gi>. Value passed via
            <att>cssClass</att> should contain a name, or multiple names, of CSS classes to be
          passed through to the output. It is understood that definitions for these class names will
          be provided in an external stylesheet.-->
        <!-- Just imagine you have to tell your designer to adjust all his neatly organised stuff to the arbitrary, non-telling class names produced by the PM.
          to specify persistent and human/designer-friendly class names to be passed through to the output
          the intention that designer can specify necessary styling in static css
          Also, in a real-world app you'll have a mix of static and dynamic content, and you want to reuse your classes for both in a consistent way.
           -->
        <!-- Here is an example of a processing model for table elements using <att>cssClass</att>. The
          intent is that if there are informations on source formatting preserved in
            <att>rendition</att> attributes on table rows or cells, these should be applied, but
          otherwise classes from Bootstrap framework should be used to provide pretty formatting for
          tables. <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec mode="change" ident="table">
              <!-\- Preserve original rendition for tables which contain @rendition hints -\->
              <model predicate=".//row/@rendition or .//cell/@rendition" behaviour="table"
                useSourceRendition="true"/>
              <!-\- Use bootstrap for default table styling -\->
              <model behaviour="table" useSourceRendition="true"
                cssClass="table table-hover table-bordered"/>
            </elementSpec>
          </egXML>
        </p>-->
      </div>
      <div type="div3" xml:id="TDPMMC">
        <head>Model Contexts and Outputs</head>
        <p
        >Sometimes different processing models are required for the same element in different contexts. For
          example, we may wish to process the <gi
          >quote</gi> element as an inline italic element when it
          appears inside a <gi
          >p</gi> element, but as an indented block when it appears elsewhere. To achieve
          this, we need to change the specification for the <gi
          >quote</gi> element to include two
            <gi>model</gi> elements as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-aq"
          >
            <elementSpec ident="quote" mode="change"><model
                predicate="ancestor::p"
                behaviour="inline"
              >
                <outputRendition>font-style: italic;</outputRendition>
              </model>
              <model behaviour="block">
                <outputRendition>left-margin: 2em;</outputRendition>
              </model></elementSpec>
          </egXML>
           As noted above, these two models are mutually exclusive. The first processing model will be used
          only for <gi
          >quote</gi> elements which match the XPath expression given as value for the
            <att
          >predicate</att> attribute. All other element occurrences will use the second processing
          model.</p>
        <p
        >When, as here, multiple behaviours are required for the same element, it will often be the case
          that the appropriate processing will depend on the context. It may however be the case that the
          choice of an appropriate model will be made on the basis of the intended output. For example, we
          might wish to define quite different behaviours when a document is to be displayed on a mobile
          device and when it is to be displayed on a desktop screen. Different behaviours again might be
          specified for a print version intended for the general reader, and for a print version aimed at the
          technical specialist.</p>
        <p>The <gi
          >modelGrp</gi> element can be used to group together all the processing models which have in
          common a particular intended output, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-cj"
          >
            <modelGrp output="mobile">
              <model behaviour="inline" predicate="@rend='inline'">
                <outputRendition>font-size: 7pt;</outputRendition>
              </model>
              <model behaviour="block" predicate="@rend='block'">
                <outputRendition>text-color: red;</outputRendition>
              </model>
            </modelGrp>
            <modelGrp output="print">
              <model behaviour="inline" predicate="@rend='inline'">
                <outputRendition>font-size: 12pt;</outputRendition>
              </model>
              <model
                behaviour="block"
                useSourceRendition="true"
                predicate="@rend='block'"
              >
                <outputRendition>text-align: center;</outputRendition>
              </model>
            </modelGrp>
          </egXML>
        </p>
      </div>
      <div type="div3" xml:id="TDPMMB">
        <head>Behaviours and their parameters</head>
        <p
        >In the examples above we have used without explanation or definition two simple
            <term>behaviours</term>: <ident>inline</ident> and <ident
          >block</ident>, but many other behaviours
          are possible. A list of recommended behaviour names forms part of the specification for the element
            <gi
          >model</gi>. A processing model can specify any named behaviour, some of which have additional
            <term>parameters</term>. The <ident>parameters</ident> of a <ident
          >behaviour</ident> resemble the
          arguments of a function in many programming languages: they provide names which can be used to
          distinguish particular parts of the input data available to the process used to implement the
          behaviour in question.</p>
        <p
        >The following elements are used to represent and to define parameters: <specList
          >
            <specDesc key="param" atts="name" />
            <specDesc key="paramList" />
            <specDesc key="paramSpec" />
          </specList></p>
        <p
        >By default, a processor implementing the TEI processing model for a particular element has
          available to it as input data the content of the element itself, and all of its children. One or
          more <gi>param</gi> elements may be supplied within a <gi
          >model</gi> element to specify
            <term
          >parameters</term> which modify this, either by selecting particular parts of the default
          input data, or by selecting data which would not otherwise be available. In either case, the value
          supplied for the parameter is given as an XPath expression, evaluated with respect to the element
          node being processed. An arbitrary name (defined in the corresponding <gi
          >paramSpec</gi>) is also
          supplied to a processor to identify each parameter.</p>
        <p>For example, an element such as the TEI <gi
          >ref</gi> element will probably be associated with a
          processing model which treats it as a hyperlink. But a hyperlink (in most implementations) often has
          two associated pieces of information: the address indicated, and some textual content serving to
          label the link . In HTML, the former is provided as value of the <att
            scheme="HTML"
          >href</att>
          element, and the latter by the content of an <gi
            scheme="HTML"
          >a</gi> element. In the following
          processing model we define a behaviour called <ident
          >link</ident>, which will use whatever is
          indicated by the parameter called <ident>uri</ident>
          <!--, and the latter by a parameter
          called <ident>content</ident>, both of which are -->
          to provide the former, while the latter is provided by the content of the <gi
          >ref</gi> element itself:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-uz"
            source="#UND"
          >
            <elementSpec ident="ref" mode="add">
              <model behaviour="link">
                <param name="uri" value="@target" />
                <param name="content" value="." />
              </model>
            </elementSpec></egXML>
           The <att>value</att> attribute of a <gi
          >param</gi> element supplies an XPath expression that
          indicates where the required value may be found. The context for this XPath is the element which is
          being processed; hence in this example, the <ident
          >uri</ident> parameter takes the value of the
            <att>target</att> attribute on the <gi
          >ref</gi> element being processed. The <ident>content</ident>
          parameter indicates that the content of that <gi
          >ref</gi> element should be provided as its value. (This parameter is not
          strictly necessary, since by default the whole content of the element being processed is always available to a processor, but
          supplying it in this way makes the procedure more explicit).
       </p>
        <p
        >All the parameters available for a given behaviour are defined as a part of the definition of the
          behaviour itself, as further discussed in section <ptr
            target="#TDPMDEF"
          /> below.</p>
        <p>As a further example, the TEI <gi
          >choice</gi> element requires a different behaviour for which the
          name <ident>alternate</ident> is proposed as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-kh"
            source="#UND"
          >
            <elementSpec ident="choice" mode="change">
              <model predicate="sic and corr" behaviour="alternate">
                <param name="default" value="corr" />
                <param name="alternate" value="sic" />
              </model></elementSpec>
          </egXML>
         The processing model shown here will be selected for processing a <gi
          >choice</gi> element which has both <gi>sic</gi> and <gi
          >corr</gi> child elements.
          The names <ident>default</ident> and <ident
          >alternate</ident> here are provided for convenience.
          The  <ident
          >default</ident> parameter provides the value of the child <gi
          >corr</gi> element, and the <ident>alternate</ident> 
            parameter will provide that of the child <gi
          >sic</gi> elements. If neither <gi
          >param</gi> element was supplied, both elements would
            still be available to an application, but the application would need to distinguish them for itself.
        </p>
        <p>A <gi
          >choice</gi> element might contain multiple corrections, each with differing values for their
            <att
          >cert</att> attribute. In the following processing model, we will accept as value of the <ident
          >default</ident> attribute only
            those child <gi>corr</gi> elements which have a value <val
          >high</val> for that attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-db"
            source="#UND"
          >
            <elementSpec ident="choice" mode="change">
              <model predicate="sic and corr" behaviour="alternate">
                <param name="default" value="corr[@cert='high']" />
                <param name="alternate" value="sic" />
              </model></elementSpec>
          </egXML>
        </p>
        <p>A <gi
          >choice</gi> element might contain several different pairs of alternate elements (<gi
          >abbr</gi>
          and <gi>expan</gi>, <gi>orig</gi> and <gi
          >reg</gi>, etc.) We might wish to group together a set of
          processing models for these, for example to determine which of the possible alternatives is
          displayed by default whenever a <gi
          >choice</gi> element is processed for output to the web:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-it"
            source="#UND"
          >
            <elementSpec ident="choice" mode="change">
              <modelGrp output="web">
                <model predicate="sic and corr" behaviour="alternate">
                  <param name="default" value="corr[@cert='high']" />
                  <param name="alternate" value="sic" />
                </model>
                <model predicate="abbr and expan" behaviour="alternate">
                  <param name="default" value="expan[1]" />
                  <param name="alternate" value="abbr" />
                </model>
                <model predicate="orig and reg" behaviour="alternate">
                  <param name="default" value="reg" />
                  <param name="alternate" value="orig" />
                </model></modelGrp>
            </elementSpec>
          </egXML>
        </p>
        <p
        >If nothing matches the XPath defining the value of a particular parameter (e.g. if in the above
          example there is no correction with <att>cert</att>=<val
          >high</val>) then the <ident>default</ident>
          parameter has no value. It is left to implementors to determine how null-valued parameters should be
          processed.</p>
      </div>
      <div type="div3" xml:id="TDPMOU">
        <head>Outputs</head>
        <p>As noted above, the <att
          >output</att> attribute is used to associate particular processing models
          with a specific type of output. The following example documents a range of processing intentions for
          the <gi
          >date</gi> element, intended to cope with at least the following three situations:</p>
        <list rend="numbered">
          <item
          >there is text inside the element, and the output is print; </item>
          <item>there is no text inside the element but there is a <att
            >when</att> attribute, and the output
            is print; </item>
          <item>there is a <att
            >when</att> attribute, there is text inside the element, and the output is
            web</item>
        </list>
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDPMOU-egXML-pf"
          source="#UND"
        >
          <elementSpec ident="date" mode="change">
            <modelGrp output="print">
              <model predicate="text()" behaviour="inline" />
              <model predicate="@when and not(text())" behaviour="inline">
                <param name="content" value="@when" />
              </model>
            </modelGrp>
            <model output="web" predicate="@when" behaviour="alternate">
              <param name="default" value="." />
              <param name="alternate" value="@when" />
            </model>
          </elementSpec>
        </egXML>
        <p
        >For output to print we supply two processing models, one for the simplest case where the content of
          the <gi
          >date</gi> is to be treated as an inline element, and the other for the case where there is
          no content and the value of the <att
          >when</att> attribute is to be used in its place. This is
          specified by a parameter, called <ident
          >content</ident> in this example. For output to web, we use
          the <ident
          >alternate</ident> behaviour discussed in the previous section to indicate that by default
          the content of the element will be used, while retaining access to the value of the <att
          >when</att>
          attribute, this time via a parameter called <ident
          >alternate</ident>.</p>
      </div>
      <div xml:id="TDPMMS">
        <head>Model sequence</head>
        <p
        > As well as being combined to form model groups, several models may be combined to form a
            <term
          >model sequence</term>. All of the individual components of a model sequence are understood
          to be applied, rather than considered to be mutually exclusive alternatives. For example, we might
          wish to define two different behaviours for a <gi
          >note</gi> element: the inline behaviour should be
          used to display the value of the note number (given by its <att
          >n</att> attribute), while a
          different behaviour (here called <ident
          >footnote</ident>) should be used to display the content of
          the element at a specified place, given by the parameter <ident
          >place</ident>. Because both of these
          actions are required, the two models are grouped by a <gi
          >modelSequence</gi> element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMS-egXML-ym"
            source="#UND"
          >
            <elementSpec ident="note" mode="change">
              <modelSequence output="print">
                <model behaviour="inline">
                  <param name="content" value="@n" />
                </model>
                <model behaviour="footnote">
                  <param name="place" value="'foot'" />
                </model>
              </modelSequence>
            </elementSpec>
          </egXML>
        </p>
        <p>The value of the parameter called <ident
          >place</ident> above is an XPath expression supplying an
          arbitrary string (<q
          >foot</q>), which is therefore quoted. It is left to implementors to validate or
          constrain the possible values for such expressions.</p>
      </div>
      <!-- another example would be nice -->
      <div xml:id="TDPMDEF">
        <head>Defining a processing model</head>
        <p
        >The processing model for an element is defined using some combination of <gi
          >model</gi>,
            <gi>modelSequence</gi>, or <gi>modelGrp</gi> elements within the <gi
          >elementSpec</gi> element containing its specification.
          The processing to be carried out is defined by means of the behaviour specified for each
            <gi
          >model</gi> element, possibly supplying specified values for a number of named parameters. The
          parameters available for a given behaviour are specified using a number of <gi
          >param</gi> elements
          grouped together in a <gi>paramList</gi> element. This <gi
          >paramList</gi> is supplied within the
            <gi
          >valItem</gi> used to document and name the behaviour. Here for example is the <gi
          >valItem</gi>
          which defines the <ident>link</ident> behaviour presented above:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-jc"
          >
            <valItem ident="link">
              <desc>create a hyperlink</desc>
              <paramList>
                <paramSpec ident="content">
                  <desc
                  >supplies the location of some content describing the link</desc>
                </paramSpec>
                <paramSpec ident="uri">
                  <desc>supplies the location of the intended hyperlink</desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>Similarly the <gi
          >valItem</gi> which defines the behaviour named <ident
          >alternate</ident> includes specifications for two
          parameters: one also called <ident
          >alternate</ident> and the other called <ident>default</ident>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-uc"
          >
            <valItem ident="alternate">
              <desc
                versionDate="2015-08-21"
                xml:lang="en"
              >support display of alternative visualisations, for
                example by displaying the preferred content, by displaying both in parallel, or by toggling
                between the two.</desc>
              <paramList>
                <paramSpec ident="default">
                  <desc
                    versionDate="2015-08-21"
                    xml:lang="en"
                  >supplies the location of the preferred
                    content</desc>
                </paramSpec>
                <paramSpec ident="alternate">
                  <desc
                    versionDate="2015-08-21"
                    xml:lang="en"
                  >supplies the location of the alternative
                    content</desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>The suggested behaviours provided by the <gi
          >model</gi> element are informally defined using
          commonly understood terminology, but specific details of how they should be implemented are left to
          the implementor. Such decisions may vary greatly depending on the kind of processing environment,
          the kind of output envisaged, etc. The intention is to reduce as far as possible any requirement for
          the implementor to be aware of TEI-specific rules, and to maximize the ability of the ODD to express
          processing intentions without fully specifying an implementation.</p>
      </div>
      <div type="div3" xml:id="TDPMIP">
        <head>Implementation of Processing Models</head>
        <p
        >As elsewhere in these Guidelines, the recommendations of this section are intended to be
          implementation-agnostic, not favouring any particular implementation method or technology. An
          implementor may choose, for example, whether to pre-process processing model specifications into a
          free standing <soCalled
          >pipeline</soCalled>, or to extract and process them dynamically during
          document processing. However, although implementors are generally free to interpret the processing
          model documentation according to their own requirements, some general assumptions underlie the
          recommendations made here: <list>
            <item>If a <gi>model</gi> element has no child <gi
              >param</gi> elements, the action specified by
              its behaviour should be applied to the whole element node concerned, including its child nodes
              of whatever type. If that behaviour requires distinguishing particular parts of the input, an
              implementation may choose either to make those distinctions itself, or to raise an error.</item>
            <item>If a <gi>model</gi> element has no <att
              >predicate</att> or <att>output</att> attribute then
              it is assumed to apply to all instances of the element defined in its parent
                <gi
              >elementSpec</gi> for all outputs. Otherwise its applicability depends on these
              attributes.</item>
            <item>Only one of the <gi
              >model</gi>s is to be applied for a particular instance of the element, except when they appear
              within a <gi>modelSequence</gi>
            </item>
            <item>A <soCalled
              >matching</soCalled> model is one where the element to be processed satisfies the XPath in the 
              <att>predicate</att> attribute of the <gi>model</gi> or <gi
              >modelSequence</gi> and the current 
              output method matches the method specified in the <att
              >output</att> attribute of the <gi>model</gi>, 
              <gi>modelSequence</gi>, or a containing <gi>modelGrp</gi>. A <gi
              >model</gi> or <gi>modelSequence</gi> 
              without a <att
              >predicate</att> always matches the element to be processed. A <gi
              >model</gi>, 
              <gi>modelGrp</gi>, or <gi>modelSequence</gi> without an <att
              >output</att> attribute matches any output method.</item>
            <item
            >Processing Model implementations must execute only the first matching <gi
              >model</gi> or 
              <gi>modelSequence</gi> in document order.</item>
            <item>If there are two or more <gi
              >model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att
              >output</att> attributes then the implementation should choose the
                <gi>model</gi> appropriate to the desired output. </item>
            <item>If there are two or more <gi
              >model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att
              >predicate</att> attributes then the implementation should choose the
                <gi>model</gi> whose <att
              >predicate</att> provides the most specific context (where
                <term
              >specific</term> is understood in the same way as in XSLT) <!-- need reference -->
            </item>
          </list> In the following example, which shows part of the element specification for the <gi
          >head</gi>
          element, there are two <gi
          >model</gi> elements, one with and one without a <att>predicate</att>
          attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMIP-egXML-yn"
          >
            <model behaviour="inline" predicate="parent::list">
              <desc
                versionDate="2015-03-02"
                xml:lang="en"
              >Model for list headings</desc>
              <!-- ... -->
            </model>
            <model behaviour="heading">
              <desc
                versionDate="2016-03-02"
                xml:lang="en"
              >Default model for all headings.</desc>
              <!-- ... -->
            </model>
          </egXML>
          In this example, an implementation should use the first processing model only for <gi
          >head</gi>
          elements with a <gi>list</gi> element as parent; for all other <gi
          >head</gi> elements, the second
          processing model should be used.</p>
        <!--<p> Where the models are only distinguished by the <att>output</att> attribute, then the
          taret form of output should determine which <gi>model</gi> element is applicable. In the
          case of truly ambiguous rules, the implemntation is left to decide how to process these.
          To be clear, two <gi>model</gi> elements inside an <gi>elementSpec</gi> for the
            <gi>head</gi> element with no distinguishing <att>output</att> or <att>predicate</att>
          attributes are not necessarily an error, though an implementation may decide to treat it
          as such.</p>
        <p>This lightly specified implementation model should be interpreted as broadly similar to
          the processing model for XSLT.</p>
-->
        <!-- deleted the foregoing since it repeats points already made-->
        <specGrp xml:id="TDSG6" n="Elements for documenting processing models">
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/model.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelSequence.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelGrp.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/outputRendition.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramList.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramSpec.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/param.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/att.predicate.xml"
          />
        </specGrp>
      </div>
    </div>
  </div>
  <div type="div3" xml:id="TDCLA">
    <head>Class Specifications</head>
    <p>The element <gi>classSpec</gi> is used to document either an <term
      >attribute class</term> or a
        <soCalled>model class</soCalled>, as defined in section <ptr
        target="#STEC"
      />. A corresponding
        <gi
      >classRef</gi> element may be used to select a specific named class from those available. <specList
      >
        <specDesc key="classSpec" atts="type " />
        <specDesc key="classRef" atts="expand" />
        <specDesc key="attList" atts="org" />
      </specList>
    </p>
    <p
    >A model class specification does not list all of its members. Instead, its members declare that they
      belong to it by means of a <gi
      >classes</gi> element contained within the relevant <gi>elementSpec</gi>.
      This will contain a <gi
      >memberOf</gi> element for each class of which the relevant element is a member,
      supplying the name of the relevant class. For example, the <gi
      >elementSpec</gi> for the element
        <gi>hi</gi> contains the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cb"
        xml:lang="und"
        source="#UND"
      ><classes>
          <memberOf key="model.hiLike" />
        </classes>
      </egXML>
       This indicates that the <gi
      >hi</gi> element is a member of the class with identifier <ident
        type="class"
      >model.hiLike</ident>. The <gi
      >classSpec</gi> element that documents this class contains
      the following declarations:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-sy"
      ><classSpec type="model" ident="model.hiLike">
          <desc
          >groups phrase-level elements related to highlighting that have no specific semantics </desc>
          <classes>
            <memberOf key="model.highlighted" />
          </classes>
        </classSpec>
      </egXML>
       which indicate that the class <ident
        type="class"
      >model.hiLike</ident> is actually a member (or
      subclass) of the class <ident type="class">model.highlighted</ident>.</p>
    <p
    >The function of a model class declaration is to provide another way of referring to a group of
      elements. It does not confer any other properties on the elements which constitute its membership.</p>
    <p>The attribute <att>type</att> is used to distinguish between <soCalled
      >model</soCalled> and
        <soCalled
      >attribute</soCalled> classes. In the case of attribute classes, the attributes provided by
      membership in the class are documented by an <gi
      >attList</gi> element contained within the
        <gi
      >classSpec</gi>. In the case of model classes, no further information is needed to define the class
      beyond its description, its identifier, and optionally any classes of which it is a member.</p>
    <p
    >When a model class is referenced in the content model of an element (i.e. by means of a
        <gi>classRef</gi> element within the <gi>content</gi> of an <gi
      >elementSpec</gi>), its meaning will
      depend on the value of its <att>expand</att> attribute.</p>
    <p>If this attribute is not specified, the <gi
      >classRef</gi> is interpreted to mean an alternated list of
      all the current members of the class named. For example, suppose that the members of the class <ident
        type="class"
      >model.hiLike</ident> are elements <gi>hi</gi>, <gi
        scheme="imaginary"
      >it</gi>, and <gi scheme="imaginary">bo</gi>. Then a content model such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cr"
        xml:lang="und"
        source="#UND"
      ><content>
          <classRef key="model.hiLike" />
        </content></egXML>
      would be equivalent to the explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-bz"
        xml:lang="und"
        source="#UND"
      ><content>
        <alternate>
          <elementRef key="hi" />
          <elementRef key="it" />
          <elementRef key="bo" />
        </alternate>
      </content></egXML>
      (or, to use RELAX NG compact syntax,
      <code>( hi | it | bo )</code>).
      However, a content model of <code><![CDATA[<classRef
      expand="sequence"/>]]></code> would be equivalent to the
      following explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-zi"
        xml:lang="und"
        source="#UND"
      ><content>
        <sequence>
          <elementRef key="hi" />
          <elementRef key="it" />
          <elementRef key="bo" />
      </sequence></content></egXML>
      (or, in RELAX NG compact syntax,
    <code>( hi, it, bo )</code>).</p>
    <!-- <p>The following suffixes, appended with an underscore, can be given to a class name when it is referenced in a
        content model: <list type="gloss">
          <label>alternation</label>
          <item>members of the class are alternatives</item>
          <label>sequence</label>
          <item>members of the class are to be provided in sequence</item>
          <label>sequenceOptional</label>
          <item>members of the class may be provided, in sequence, but are optional</item>
          <label>sequenceOptionalRepeatable</label>
          <item>members of the class may be provided one or more times, in sequence, but are optional</item>
          <label>sequenceRepeatable</label>
          <item>members of the class must be provided one or more times, in sequence</item>
        </list>
      </p>
      <p>Thus a reference to <ident type="class">model.hiLike_sequenceOptional</ident> in a content model would be
        equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:optional>
              <rng:ref name="hi"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="it"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="bo"/>
            </rng:optional>
          </rng:zeroOrMore></egXML> A reference to <ident type="class">model.hiLike_sequenceRepeatable</ident> would
        however be equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:oneOrMore>
              <rng:ref name="hi"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="it"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="bo"/>
            </rng:oneOrMore>
          </rng:zeroOrMore></egXML> and a reference to <ident type="class"
          >model.hiLike_sequenceOptionalRepeatable</ident> would be equivalent to: <egXML xml:lang="und"
          xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:zeroOrMore>
              <rng:ref name="hi"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="it"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="bo"/>
            </rng:zeroOrMore>
          </rng:zeroOrMore></egXML></p>
      <p>The <soCalled>sequence</soCalled> in which members of a class appear in a content model when one of the
        sequence options is used is that in which the elements are declared.</p>
      <p>In principle, all these possibilities are available to any element making reference to any class. The
          <gi>classSpec</gi> element defining the class may however limit the possibilities by means of its
          <att>generate</att> attribute, which can be used to say that this particular model may only be referenced in a
        content model with the suffixes it specifies. For example, if the <gi>classSpec</gi> for <ident type="class"
          >model.hiLike</ident> took the form <tag>classSpec ident="model.hiLike" generate="sequence
          sequenceOptional"</tag> then a content model referring to (say) <ident type="class"
          >model.hiLike_sequenceRepeatable</ident> would be regarded as invalid by an ODD processor.</p>-->
    <p>An attribute class (a <gi>classSpec</gi> of <att>type</att>
      <val>atts</val>) contains an <gi
      >attList</gi> element which lists the attributes that all the members of
      that class inherit from it. For example, the class <ident
        type="class"
      >att.interpLike</ident> defines a
      small set of attributes common to all elements which are members of that class: those attributes are
      listed by the <gi>attList</gi> element contained by the <gi
      >classSpec</gi> for <ident
        type="class"
      >att.interpLike</ident>. When processing the documentation elements for elements which are members of
      that class, an ODD processor is required to extend the <gi
      >attList</gi> (or equivalent) for such
      elements to include any attributes defined by the <gi
      >classSpec</gi> elements concerned. There is a
      single global attribute class, <ident
        type="class"
      >att.global</ident>, to which some modules contribute
      additional attributes when they are included in a schema.</p>
    <specGrp xml:id="TDSG5" n="Element specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/content.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/att.repeatable.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/model.contentPart.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/sequence.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/alternate.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/interleave.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintDecl.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraint.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attList.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attDef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/datatype.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataFacet.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/defaultVal.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valDesc.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valItem.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valList.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/textNode.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/anyElement.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/empty.xml"
      />
    </specGrp>
  </div>
  <div type="div3" xml:id="TDENT">
    <head>Macro Specifications</head>
    <p>The <gi
      >macroSpec</gi> element is used to declare and document predefined strings or patterns not
      otherwise documented by the elements described in this section. A corresponding <gi
      >macroRef</gi>
      element may be used to select a specific named pattern from those available. Patterns are used as a
      shorthand chiefly to describe common content models and datatypes, but may be used for any purpose. The
      following elements are used to represent patterns: <specList>
        <specDesc key="macroSpec" />
        <specDesc key="macroRef" atts="key" />
      </specList>
    </p>
  </div>
  <div xml:id="TDB1">
    <head>Building a TEI Schema</head>
    <!-- this lot doesnt belong here -->
    <p
    >The specification elements, and some of their children, are all members of the <ident
        type="class"
      >att.identified</ident> class, from which they inherit the following attributes: <specList
      >
        <specDesc key="att.identified" atts="ident predeclare module" />
      </specList> This attribute class is a subclass of the <ident
        type="class"
      >att.combinable</ident> class
      from which it (and some other elements) inherits the following attribute: <specList
      >
        <specDesc key="att.combinable" atts="mode" />
      </specList> This attribute class, in turn, is a subclass of the <ident
        type="class"
      >att.deprecated</ident> class, from which it inherits the following attribute: <specList
      >
        <specDesc key="att.deprecated" atts="validUntil" />
      </specList> The <att
      >validUntil</att> attribute may be used to signal an intent to remove a construct
      from future versions of the schema being specified.</p>
    <xi:include href="../../Specs/att.combinable.xml" />
    <xi:include href="../../Specs/att.identified.xml" />
    <xi:include href="../../Specs/att.deprecated.xml" />
    <p>The <gi>elementSpec</gi>, <gi>attDef</gi> and <gi
      >schemaSpec</gi> specification elements also have an
      attribute which determines which namespace to which the object being created will belong. In the case of
        <gi
      >schemaSpec</gi>, this namespace is inherited by all the elements created in the schema, unless
      they have their own <att>ns</att>. <specList>
        <specDesc key="att.namespaceable" />
      </specList>
    </p>
    <xi:include href="../../Specs/att.namespaceable.xml" />
    <p
    >These attributes are used by an ODD processor to determine how declarations are to be combined to form
      a schema or DTD, as further discussed in this section.</p>
    <!-- end of this lot -->
    <div xml:id="TDbuild">
      <head>TEI customizations</head>
      <p>As noted above, a TEI schema is defined by a <gi
        >schemaSpec</gi> element containing an arbitrary
        mixture of explicit declarations for objects (i.e. elements, classes, patterns, or macro
        specifications) and references to other objects containing such declarations (i.e. references to
        specification groups, or to modules). A major purpose of this mechanism is to simplify the process of
        defining user customizations, by providing a formal method for the user to combine new declarations
        with existing ones, or to modify particular parts of existing declarations.</p>
      <p
      >In the simplest case, a user-defined schema might just combine all the declarations from two
        nominated modules:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-kf"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="core" />
            <moduleRef key="linking" />
          </schemaSpec></egXML>
         An ODD processor, given such a document, should combine the declarations which belong to the named
        modules, and deliver the result as a schema of the requested type. It may also generate documentation
        for the elements declared by those modules. No source is specified for the modules, and the schema
        will therefore combine the declarations found in the most recent release version of the TEI Guidelines
        known to the ODD processor in use.</p>
      <p>The value specified for the <att
        >source</att> attribute, when it is supplied as a URL, specifies any
        convenient location from which the relevant ODD files may be obtained. For the current release of the
        TEI Guidelines, a URL in the form
          <code
        >http://www.tei-c.org/Vault/P5/x.y.z/xml/tei/odd/p5subset.xml</code> may be used, where
          <code>x.y.z</code> represents the P5 version number, e.g. <code
        >1.3.0</code>. Alternatively, if the
        ODD files are locally installed, it may be more convenient to supply a value such as
          <val>../ODDs/p5subset.xml"</val>.
        <!--Returning to the above example, 
<egXML xml:lang="und"
       xmlns="http://www.tei-c.org/ns/Examples"><schemaSpec
                                                    ident="example" source="http://www.tei-c.org/release/xml/tei/odd/Source/Guidelines/fr/guidelines-en.xml">
<moduleRef key="core"/>
<moduleRef key="linking"/>
</schemaSpec></egXML>
would have a similar effect, except that the French language source for the
most recent version of the Guidelines would be used instead.--></p>
      <p>The value for the <att
        >source</att> attribute may be any form of URI. A set of TEI-conformant
        specifications in a form directly usable by an ODD processor must be available at the location
        indicated. When no <att
        >source</att> value is supplied, an ODD processor may either raise an error or
        assume that the location of the current release of the TEI Guidelines is intended.</p>
      <p
      >If the source is specified in the form of a private URI, the form recommended is
          <code>aaa:x.y.z</code>, where <code
        >aaa</code> is a prefix indicating the markup language in use,
        and <code>x.y.z</code> indicates the version number. For example, <code
        >tei:1.2.1</code> should be
        used to reference release 1.2.1 of the current TEI Guidelines. When such a URI is used, it will
        usually be necessary to translate it before such a file can be used in blind interchange.</p>
      <p>The effect of a <gi
        >moduleRef</gi> element is to include in the schema all declarations provided by
        that module. This may be modified by means of the attributes <att
        >include</att> and <att>except</att>
        which allow the encoder to supply an explicit lists of elements from the stated module which are to be
        included or excluded respectively. For example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-zo"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="core" except="add del orig reg" />
            <moduleRef key="linking" include="linkGrp link" />
          </schemaSpec></egXML>
         The schema specified here will include all the elements supplied by the core module except for
          <gi>add</gi>, <gi>del</gi>, <gi>orig</gi>, and <gi
        >reg</gi>. It will also include only the
          <gi>linkGrp</gi> and <gi
        >link</gi> elements from the linking module. </p>
      <p>Alternatively, the element <gi
        >elementRef</gi> may be used to indicate explicitly which elements are
        to be included in a schema. The same effect as the preceding example might thus be achieved by the
        following:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ww"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="core" except="add del orig reg" />
            <elementRef key="linkGrp" />
            <elementRef key="link" />
          </schemaSpec></egXML>
         Note that in this last case, there is no need to specify the name of the module from which the two
        element declarations are to be found; in the TEI scheme, element names are unique across all modules.
        The module is simply a convenient way of grouping together a number of related declarations.</p>
      <p
      >In the same way, a schema may select a subset of the attributes available in a specific class, 
      using the <gi>classRef</gi> element to point to an attribute class:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-oq"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
          <moduleRef key="tei" />
          <!-- ... -->
          <classRef key="att.global.linking" include="corresp" />
          <!-- ... -->
        </schemaSpec></egXML>
        Here, only the <att
        >corresp</att> attribute is included; the other attributes in the class
        are not available. The same effect can be achieved using <att
        >except</att>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-om"
          xml:lang="en"
          source="#UND"
        ><schemaSpec ident="example">
          <moduleRef key="tei" />
          <!-- ... -->
          <classRef
              key="att.global.linking"
              except="copyOf exclude next prev sameAs select synch"
            />
          <!-- ... -->
        </schemaSpec></egXML>
      </p>
      <p
      >A schema may also include declarations for new elements, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ys"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="header" />
            <moduleRef key="verse" />
            <elementSpec ident="soundClip">
              <classes><memberOf key="model.pPart.data" /></classes>
            </elementSpec>
          </schemaSpec></egXML>
         A declaration for the element <gi
          scheme="imaginary"
        >soundClip</gi>, which is not defined in the TEI
        scheme, will be added to the output schema. This element will also be added to the existing TEI class
          <ident
          type="class"
        >model.pPart.data</ident>, and will thus be available in TEI conformant
        documents. Attributes from existing TEI classes could be added to the new element using <gi
        >attRef</gi>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-de"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
          <moduleRef key="header" />
          <moduleRef key="verse" />
          <elementSpec ident="soundClip">
            <classes><memberOf key="model.pPart.data" /></classes>
            <attList>
              <attRef class="att.global.source" key="source" />
            </attList>
          </elementSpec>
        </schemaSpec></egXML>
        This will provide the <att>source</att> attribute from the <ident
          type="class"
        >att.global.source</ident> class on the new 
        <gi scheme="imaginary">soundClip</gi> element.
      </p>
      <p
      >A schema might also include re-declarations of existing elements, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-wi"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="header" />
            <moduleRef key="teistructure" />
            <elementSpec ident="head" mode="change">
              <content><macroRef key="macro.xtext" /></content>
            </elementSpec>
          </schemaSpec>
        </egXML>
         The effect of this is to redefine the content model for the element <gi
        >head</gi> as plain text, by
        over-riding the <gi>content</gi> child of the selected <gi
        >elementSpec</gi>. The attribute
        specification <code
        >mode="change"</code> has the effect of over-riding only those children elements of
        the <gi
        >elementSpec</gi> which appear both in the original specification and in the new specification
        supplied above: <gi
        >content</gi> in this example. Note that if the value for <att
        >mode</att> were
          <val
        >replace</val>, the effect would be to replace all children elements of the original
        specification with the children elements of the new specification, and thus (in this example) to
        delete all of them except <gi>content</gi>.</p>
      <p
      >A schema may not contain more than two declarations for any given component. The value of the
          <att
        >mode</att> attribute is used to determine exactly how the second declaration (and its
        constituents) should be combined with the first. The following table summarizes how a processor should
        resolve duplicate declarations; the term <term
        >identifiable</term> refers to those elements which can
        have a <att>mode</att> attribute: <table xml:id="TDbuild-table-ue">
          <row role="label">
            <cell>mode value</cell>
            <cell>existing declaration</cell>
            <cell>effect</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>no</cell>
            <cell
            >add new declaration to schema; process its children in add mode</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>yes</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>yes</cell>
            <cell
            >retain existing declaration; process new children in replace mode; ignore existing
              children</cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>yes</cell>
            <cell
            >process identifiable children according to their modes; process unidentifiable children in
              replace mode; retain existing children where no replacement or change is provided </cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>yes</cell>
            <cell>ignore existing declaration and its children</cell>
          </row>
        </table>
      </p>
    </div>
    <div type="div3" xml:id="ST-aliens">
      <head>Combining TEI and Non-TEI Modules</head>
      <p
      >In the simplest case, all that is needed to include a non-TEI module in a schema is to reference its
        RELAX NG source using the <att>url</att> attribute on <gi
        >moduleRef</gi>. The following specification,
        for example, creates a schema in which declarations from the non-TEI module <ident
          type="file"
        >svg11.rng</ident> (defining Standard Vector Graphics) are included. To avoid any risk of name
        clashes, the schema specifies that all TEI patterns generated should be prefixed by the string "TEI_".
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-oe"
          xml:lang="und"
          source="#UND"
        >
          <schemaSpec prefix="TEI_" ident="testsvg" start="TEI svg">
            <moduleRef key="header" />
            <moduleRef key="core" />
            <moduleRef key="tei" />
            <moduleRef key="textstructure" />
            <moduleRef url="svg11.rng" />
          </schemaSpec></egXML>
      </p>
      <p
      >This specification generates a single schema which might be used to validate either a TEI document
        (with the root element <gi
        >TEI</gi>), or an SVG document (with a root element <gi
        >svg:svg</gi>), but
        would <emph>not</emph> validate a TEI document containing <gi
        >svg:svg</gi> or other elements from the
        SVG language. For that to be possible, the <gi
        >svg:svg</gi> element must become a member of a TEI
        model class (<ptr
          target="#STEC"
        />), so that it may be referenced by other TEI elements. To achieve
        this, we modify the last <gi
        >moduleRef</gi> in the above example as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-bm"
          xml:lang="und"
          source="#UND"
        >
          <moduleRef url="svg11.rng">
            <content>
              <rng:define name="TEI_model.graphicLike" combine="choice">
                <rng:ref name="svg" />
              </rng:define>
            </content>
          </moduleRef>
        </egXML>
      </p>
      <p>This states that when the declarations from the <ident
          type="file"
        >svg11.rng</ident> module are
        combined with those from the other modules, the declaration for the model class <ident
          type="class"
        >model.graphicLike</ident> in the TEI module should be extended to include the element
          <gi
        >svg:svg</gi> as an alternative. This has the effect that elements in the TEI scheme which define
        their content model in terms of that element class (notably <gi
        >figure</gi>) can now include it. A
        RELAX NG schema generated from such a specification can be used to validate documents in which the TEI
          <gi
        >figure</gi> element contains any valid SVG representation of a graphic, embedded within an
          <gi>svg:svg</gi> element.</p>
      <!-- add something on @base attribute ? -->
    </div>
    <div type="div2" xml:id="TD-LinkingSchemas">
      <head>Linking Schemas to XML Documents</head>
      <p>Schemas can be linked to XML documents by means of the <tag
          type="pi"
        >?xml-model?</tag> processing
        instruction described in the W3C Working Group Note <title
          level="m"
        >Associating Schemas with XML
          documents</title> (<ptr
          target="https://www.w3.org/TR/xml-model/"
        />). <tag
          type="pi"
        >?xml-model?</tag> can be used for any type of schema, and may be used for multiple schemas: <eg
          xml:space="preserve"
        ><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
<?xml-model href="checkLinks.sch" type="application/xml" schematypens="http://purl.oclc.org/dsdl/schematron" ?>
<?xml-model href="tei_tite.odd" type="application/tei+xml" schematypens="http://www.tei-c.org/ns/1.0" ?>]]></eg>
        This example includes a standard RELAX NG schema, a Schematron schema which might be used for checking
        that all pointing attributes point at existing targets, and also a link to the TEI ODD file from which
        the RELAX NG schema was generated. See also <ptr
          target="#HDSCHSPEC"
        /> for details of another method
        of linking an ODD specification into your file by including a <gi
        >schemaSpec</gi> element in
          <gi>encodingDesc</gi>.</p>
    </div>
  </div>
  <div type="div2" xml:id="TDformal">
    <head>Module for Documentation Elements</head>
    <p
    >The module described in this chapter makes available the following components:
    <moduleSpec xml:id="DTDDTD" ident="tagdocs">
        <idno type="FPI">Documentation Elements</idno>
        <desc
          xml:lang="en"
          versionDate="2019-07-07"
        >Documentation of TEI and other XML markup languages</desc>
        <desc
          xml:lang="fr"
          versionDate="2018-07-12"
        >Éléments de déclaration d’un modèle</desc>
        <desc xml:lang="zh-TW" versionDate="2018-07-12">TEI模組說明</desc>
        <desc
          xml:lang="it"
          versionDate="2018-07-12"
        >Documentazione dei moduli TEI</desc>
        <desc
          xml:lang="pt"
          versionDate="2018-07-12"
        >Documentação dos módulos TEI</desc>
        <desc xml:lang="ja" versionDate="2018-07-12">タグ定義モジュール</desc>
    </moduleSpec>
    The selection and combination of modules to form a TEI schema is
    described in <ptr target="#STIN" />.</p> <p>The elements described
    in this chapter are all members of one of three classes: <ident
        type="class"
      >model.oddDecl</ident>, <ident
        type="class"
      >model.oddRef</ident>, or <ident
        type="class"
      >model.phrase.xml</ident>, with the exceptions of
    <gi>schemaSpec</gi> (a member of <ident
        type="class"
      >model.divPart</ident>) and both <gi>eg</gi> and <gi>egXML</gi>
    (members of <ident type="class">model.common</ident> and <ident
        type="class"
      >model.egLike</ident>). All of these classes are
    declared along with the other general TEI classes, in the basic
    structure module documented in <ptr target="#ST" />.</p>
    <p>In addition, some elements are members of the <ident
        type="class"
      >att.identified</ident> class, which is documented in
    <ptr target="#TDbuild" /> above.</p>
    <specGrp>
      <specGrpRef target="#TDSG1" />
      <specGrpRef target="#TDSG2" />
      <specGrpRef target="#TDSG3" />
      <specGrpRef target="#TDSG4" />
      <specGrpRef target="#TDSG5" />
    </specGrp>
  </div>
</div>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:rng="http://relaxng.org/ns/structure/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xmlns:xi="http://www.w3.org/2001/XInclude"
  type="div1"
  xml:id="TD"
  n="27"
>
  <head>Documentation Elements</head>
  <p
  >This chapter describes a module which may be used for the documentation of the XML elements and element
    classes which make up any markup scheme, in particular that described by the TEI Guidelines, and also for
    the automatic generation of schemas or DTDs conforming to that documentation. It should be used also by
    those wishing to customize or modify these Guidelines in a conformant manner, as further described in
    chapters <ptr target="#MD" /> and <ptr
      target="#CF"
    /> and may also be useful in the documentation of any
    other comparable encoding scheme, even though it contains some aspects which are specific to the TEI and
    may not be generally applicable.</p>
  <p
  >An overview of the kind of processing environment envisaged for the module described by this chapter may
    be helpful. In the remainder of this chapter we refer to software which provides such a processing
    environment as an <term>ODD processor</term>.<note
      place="bottom"
    >ODD is short for <q>One Document Does it
        all</q>, and was the name invented by the original TEI Editors for the predecessor of the system
      currently used for this purpose. See further <ptr
        target="#Burnard1995b"
      /> and <ptr
        target="#TD-BIBL-01"
      />.</note> Like any other piece of XML software, an ODD processor may be instantiated in many ways: the
    current system uses a number of XSLT stylesheets which are freely available from the TEI, but this
    specification makes no particular assumptions about the tools which will be used to provide an ODD
    processing environment.</p>
  <p
  >As the name suggests, an ODD processor uses a single XML document to generate multiple outputs. These
    outputs will include: <list rend="bulleted">
      <item
      >formal reference documentation for elements, attributes, element classes, patterns, etc. such as
        those provided in <ptr target="#REF-ELEMENTS" /> below;</item>
      <item
      >detailed descriptive documentation, embedding some parts of the formal reference documentation,
        such as the tag description lists provided in this and other chapters of these Guidelines;</item>
      <item
      >declarative code for one or more XML schema languages, such as RELAX NG, W3C Schema, ISO
        Schematron, or DTD.</item>
      <!-- item>declarative code for fragments which can be assembled to make up
an XML Document Type Declaration.</item-->
    </list>
  </p>
  <p
  >The input required to generate these outputs consists of running prose, and special purpose elements
    documenting the components (elements, classes, etc.) which are to be declared in the chosen schema
    language. All of this input is encoded in XML using elements defined in this chapter. In order to support
    more than one schema language, these elements constitute a comparatively high-level model which can then
    be mapped by an ODD processor to the specific constructs appropriate for the schema language in use.
    Although some modern schema languages such as RELAX NG or W3C Schema natively support self-documentary
    features of this kind, we have chosen to retain the ODD model, if only for reasons of compatibility with
    earlier versions of these Guidelines. For reasons of backwards compatibility, the ISO standard XML schema
    language RELAX NG (<ptr
      target="http://www.relaxng.org"
    />) may be used as a means of declaring content
    models and datatypes, but it is also possible to express content models using native TEI XML constructs.
    We also use the ISO Schematron language to define additional constraints beyond those expressed in the
    content model, as further discussed in <ptr
      target="#TDTAGCONS"
    /> below.</p>
  <p>In the TEI system, a <term
    >schema</term> is built by combining element and attribute declarations, more
    or less as required. Each element is documented by an appropriate <term
    >specification element</term> and
    has an identifier unique across the whole TEI scheme. For convenience, these specifications are grouped
    into a number of discrete <term
    >modules</term>, which can also be combined more or less as required. Each
    major chapter of these Guidelines defines a distinct module. Each module declares a number of
      <term
    >elements</term> specific to that module, and may also populate particular <term
    >classes</term>.
    All classes are available globally, irrespective of the module in which they are declared; particular
    modules extend the meaning of a class by adding elements or attributes to it. Wherever possible, element
    content models are defined in terms of classes rather than in terms of specific elements. Modules can also
    declare particular <term
    >patterns</term>, which act as short-cuts for commonly used content models or
    class references.</p>
  <p
  >In the present chapter, we discuss the components needed to support this system. In addition, section
      <ptr
      target="#TDphrase"
    /> discusses some general purpose elements which may be useful in any kind of
    technical documentation, wherever there is need to talk about technical features of an XML encoding such
    as element names and attributes. Section <ptr
      target="#TDmodules"
    /> discusses the elements which are used
    to document XML <term
    >modules</term> and their high-level components. Section <ptr
      target="#TDcrystals"
    />
    discusses the elements which document XML elements and their attributes, element classes, and generic
    patterns or macros. Finally, section <ptr
      target="#TDformal"
    /> provides a summary overview of the elements
    provided by this module.</p>
  <div type="div2" xml:id="TDphrase">
    <head>Phrase Level Documentary Elements</head>
    <div type="div3" xml:id="TDphraseTE">
      <head>Phrase Level Terms</head>
      <p
      >In any kind of technical documentation, the following phrase-level elements may be found useful for
        marking up strings of text which need to be distinguished from the running text because they come from
        some formal language: <specList>
          <specDesc key="code" atts="lang" />
          <specDesc key="ident" />
        </specList> Like other phrase-level elements used to indicate the semantics of a typographically
        distinct string, these are members of the <ident
          type="class"
        >model.emphLike</ident> class. They are
        available anywhere that running prose is permitted when the module defined by this chapter is included
        in a schema.</p>
      <p>The <gi>code</gi> and <gi
        >ident</gi> elements are intended for use when citing brief passages in some
        formal language such as a programming language, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-mq"
          source="#UND"
        >
          <p>If the variable <ident
            >z</ident> has a value of zero, a statement such as <code
            >x=y/z</code> will
            usually cause a fatal error.</p>
        </egXML>
      </p>
      <p
      >If the cited phrase is a mathematical or chemical formula, the more specific <gi
        >formula</gi> element
        defined by the <ident type="module">figures</ident> module (<ptr
          target="#FTFOR"
        />) may be more
        appropriate.</p>
      <p
      >A further group of similar phrase-level elements is also defined for the special case of representing
        parts of an XML document: <specList>
          <specDesc key="att" />
          <specDesc key="gi" />
          <specDesc key="tag" />
          <specDesc key="val" />
        </specList> These elements constitute the <ident
          type="class"
        >model.phrase.xml</ident> class, which is
        also a subclass of <ident
          type="class"
        >model.phrase</ident>. They are also available anywhere that
        running prose is permitted when the module defined by this chapter is included in a schema.</p>
      <p
      >As an example of the recommended use of these elements, we quote from an imaginary TEI working paper:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-ak"
          source="#NONE"
        ><p>The <gi>gi</gi> element is used to tag element
            names when they appear in the text; the <gi
            >tag</gi> element however is used to show how a tag as
            such might appear. So one might talk of an occurrence of the <gi
            >blort</gi> element which had been
            tagged <tag>blort type='runcible'</tag>. The <att
            >type</att> attribute may take any name token as
            value; the default value is <val
            >spqr</val>, in memory of its creator.</p></egXML>
      </p>
      <p
      >Within technical documentation, it is also often necessary to provide more extended examples of usage
        or to present passages of markup for discussion. The following special elements are provided for these
        purposes: <specList>
          <specDesc key="eg" />
          <specDesc key="egXML" />
        </specList>
      </p>
      <p>Like the <gi>code</gi> element, the <gi
        >egXML</gi> element is used to mark strings of formal code, or
        passages of XML markup. The <gi
        >eg</gi> element may be used to enclose any kind of example, which will
        typically be rendered as a distinct block, possibly using particular formatting conventions, when the
        document is processed. It is a specialized form of the more general <gi
        >q</gi> element provided by the
        TEI core module. In documents containing examples of XML markup, the <gi
        >egXML</gi> element should be
        used for preference, as further discussed below in <ptr
          target="#TDeg"
        />, since the content of this
        element can be checked for well-formedness.</p>
      <p>These elements are added to the class <ident
          type="class"
        >model.egLike</ident> when this module is
        included in a schema. That class is a part of the general <ident
          type="class"
        >model.inter</ident>
        class, thus permitting <gi>eg</gi> or <gi
        >egXML</gi> elements to appear either within or between
        paragraph-like elements.</p>
    </div>
    <div type="div3" xml:id="TDphraseEA">
      <head>Element and Attribute Descriptions</head>
      <p
      >Within the body of a document using this module, the following elements may be used to reference
        parts of the specification elements discussed in section <ptr
          target="#TDcrystals"
        />, in particular
        the brief prose descriptions these provide for elements and attributes. <specList
        >
          <specDesc key="specList" />
          <specDesc key="specDesc" atts="atts" />
        </specList>
      </p>
      <p>TEI practice recommends that a <gi
        >specList</gi> listing the elements under discussion introduce each
        subsection of a module's documentation. The source for the present section, for example, begins as
        follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseEA-egXML-jl"
          source="#SELF"
        >
          <div>
            <head>Element and Attribute Descriptions</head>
            <p
            >Within the body of a document using this module, the following elements may be used to reference parts of the specification elements
discussed in section <ptr
                target="#TDcrystals"
              />, in particular the brief prose descriptions these provide for elements and attributes.
              <specList>
                <specDesc key="specList" />
                <specDesc key="specDesc" atts="atts" />
              </specList></p>
            <p>TEI practice recommends that a <gi
              >specList</gi> listing the elements under … </p>
            <!-- ... -->
          </div>
        </egXML>
      </p>
      <p>When formatting the <gi
        >ptr</gi> element in this example, an ODD processor might simply generate the
        section number and title of the section referred to, perhaps additionally inserting a link to the
        section. In a similar way, when processing the <gi
        >specDesc</gi> elements, an ODD processor may
        recover relevant details of the elements being specified (<gi
        >specList</gi> and <gi>specDesc</gi> in
        this case) from their associated declaration elements: typically, the details recovered will include a
        brief description of the element and its attributes. These, and other data, will be stored in a
        specification element elsewhere within the current document, or they may be supplied by the ODD
        processor in some other way, for example from a database. For this reason, the link to the required
        specification element is always made using a TEI-defined key rather than an XML IDREF value. The ODD
        processor uses this key as a means of accessing the specification element required. There is no
        requirement that this be performed using the XML ID/IDREF mechanism, but there is an assumption that
        the identifier be unique.</p>
      <p>A <gi
        >specDesc</gi> generates in the documentation the identifier, and also the contents of the
          <gi
        >desc</gi> child of whatever specification element is indicated by its <att
        >key</att> attribute,
        as in the example above. Documentation for any attributes specified by the <att
        >atts</att> attribute
        will also be generated as an associated attribute list.</p>
      <specGrp xml:id="TDSG1" n="Phrase-level elements for tag documentation">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/att.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/code.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/eg.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/egXML.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/gi.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/ident.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/tag.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/val.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specList.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specDesc.xml"
        />
      </specGrp>
    </div>
  </div>
  <div type="div2" xml:id="TDmodules">
    <head>Modules and Schemas</head>
    <p
    >As mentioned above, the primary purpose of this module is to facilitate the documentation and creation
      of an XML schema derived from the TEI Guidelines. The following elements are provided for this purpose: <specList
      >
        <specDesc key="schemaSpec" />
        <specDesc key="moduleSpec" />
        <specDesc key="moduleRef" atts="include except" />
        <specDesc key="specGrp" />
        <specDesc key="specGrpRef" />
        <specDesc key="attRef" />
        <specDesc key="elementRef" />
      </specList>
      <!-- HIC DESUNT MULTA --> A <term
      >module</term> is a convenient way of grouping together element and
      other declarations, and of associating an externally-visible name with the resulting group. A
        <term
      >specification group</term> performs essentially the same function, but the resulting group is
      not accessible outside the scope of the ODD document in which it is defined, whereas a module can be
      accessed by name from any TEI schema specification. Elements, and their attributes, element classes, and
      patterns are all individually documented using further elements described in section <ptr
        target="#TDcrystals"
      /> below; part of that specification includes the name of the module to which the
      component belongs.</p>
    <p
    >An ODD processor generating XML DTD or schema fragments from a document marked up according to the
      recommendations of this chapter will generate such fragments for each <gi
      >moduleSpec</gi> element found.
      For example, the chapter documenting the TEI module for names and dates contains a module specification
      like the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-au"
        source="#SELF"
      >
        <moduleSpec ident="namesdates">
          <idno type="FPI">Names and Dates</idno>
          <desc>Additional elements for names and dates</desc>
        </moduleSpec>
      </egXML>
       together with specifications for all the elements, classes, and patterns which make up that module,
      expressed using <gi>elementSpec</gi>, <gi>classSpec</gi>, or <gi
      >macroSpec</gi> elements as appropriate.
      (These elements are discussed in section <ptr
        target="#TDcrystals"
      /> below.) Each of those
      specifications carries a <att
      >module</att> attribute, the value of which is <code>namesdates</code>. An
      ODD processor encountering the <gi
      >moduleSpec</gi> element above can thus generate a schema fragment for
      the TEI <ident
        type="module"
      >namesdates</ident> module that includes declarations for all the elements
      (etc.) which reference it.</p>
    <p
    >In most realistic applications, it will be desirable to combine more than one module together to form a
      complete <term
      >schema</term>. A schema consists of references to one or more modules or specification
      groups, and may also contain explicit declarations or redeclarations of elements (see further <ptr
        target="#TDbuild"
      />). Any combination of modules can be used to create a schema <note
        place="bottom"
      >The distinction between base and additional tagsets in earlier versions of the TEI scheme has not
        been carried forward into P5.</note>
    </p>
    <p
    >A schema can combine references to TEI modules with references to other (non-TEI) modules using
      different namespaces, for example to include mathematical markup expressed using MathML in a TEI
      document. By default, the effect of combining modules is to allow all of the components declared by the
      constituent modules to coexist (where this is syntactically possible: where it is not—for example,
      because of name clashes—a schema cannot be generated). It is also possible to over-ride declarations
      contained by a module, as further discussed in section <ptr
        target="#TDbuild"
      /></p>
    <p
    >It is often convenient to describe and operate on sets of declarations smaller than the whole, and to
      document them in a specific order: such collections are called <term
      >specGrps</term> (specification
      groups). Individual <gi
      >specGrp</gi> elements are identified using the global <att>xml:id</att>
      attribute, and may then be referenced from any point in an ODD document using the <gi
      >specGrpRef</gi>
      element. This is useful if, for example, it is desired to describe particular groups of elements in a
      specific sequence. Note however that the order in which element declarations appear within the schema
      code generated from an ODD file element is not in general affected by the order of declarations within a
        <gi>specGrp</gi>.</p>
    <p
    >An ODD processor will generate a piece of schema code corresponding with the declarations contained by
      a <gi
      >specGrp</gi> element in the documentation being output, and a cross-reference to such a piece of
      schema code when processing a <gi
      >specGrpRef</gi>. For example, if the input text reads
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-yd"
        source="#NONE"
      ><p>This module contains three red elements: <specGrp xml:id="RED">
            <elementSpec ident="beetroot"><!-- ... --></elementSpec>
            <elementSpec ident="east"><!-- ... --></elementSpec>
            <elementSpec ident="rose"><!-- ... --></elementSpec>
          </specGrp> and two blue ones: <specGrp xml:id="BLUE">
            <elementSpec ident="sky"><!-- ... --></elementSpec>
            <elementSpec ident="bayou"><!-- ... --></elementSpec>
          </specGrp></p>
      </egXML>
       then the output documentation will replace the two <gi
      >specGrp</gi> elements above with a
      representation of the schema code declaring the elements <gi
        scheme="imaginary"
      >beetroot</gi>, <gi scheme="imaginary">east</gi>, and <gi
        scheme="imaginary"
      >rose</gi> and that declaring the elements <gi
        scheme="imaginary"
      >sky</gi> and <gi
        scheme="imaginary"
      >bayou</gi> respectively. Similarly, if the
      input text contains elsewhere a passage such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-oo"
        source="#NONE"
      ><div>
          <head>An overview of the imaginary module</head>
          <p
          >The imaginary module contains declarations for coloured things: <specGrpRef
              target="#RED"
            />
            <specGrpRef target="#BLUE" />
          </p>
        </div></egXML>
       then the <gi
      >specGrpRef</gi> elements may be replaced by an appropriate piece of reference text such as
        <q
      >The RED elements were declared in section 4.2 above</q>, or even by a copy of the relevant
      declarations. As stated above, the order of declarations within the imaginary module described above
      will not be affected in any way. Indeed, it is possible that the imaginary module will contain
      declarations not present in any specification group, or that the specification groups will refer to
      elements that come from different modules. Specification groups are always local to the document in
      which they are defined, and cannot be referenced externally (unlike modules).</p>
    <specGrp xml:id="TDSG2" n="Modules and Specification Groups">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/schemaSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrp.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrpRef.xml"
      />
      <!--&stringVal;-->
    </specGrp>
  </div>
  <div type="div2" xml:id="TDcrystals">
    <head>Specification Elements</head>
    <p
    >The following elements are used to specify elements, classes, patterns, and datatypes: <specList
      >
        <specDesc key="elementSpec" />
        <specDesc key="classSpec" atts="generate" />
        <specDesc key="macroSpec" />
        <specDesc key="dataSpec" />
      </specList>
    </p>
    <p>Unlike most elements in the TEI scheme, each of these <soCalled
      >specification elements</soCalled> has a
      fairly rigid internal structure consisting of a large number of child elements which are always
      presented in the same
      order.
      Furthermore, since these elements all describe markup objects in broadly similar ways, they have several
      child elements in common. In the remainder of this chapter, we discuss first the elements which are
      common to all the specification elements, and then those which are specific to a particular type.</p>
    <p
    >Specification elements may appear at any point in an ODD document, both between and within paragraphs
      as well as inside a <gi
      >specGrp</gi> element, but the specification element for any particular component
      may only appear once (except in the case where a modification is being defined; see further <ptr
        target="#TDbuild"
      />). The order in which they appear will not affect the order in which they are
      presented within any schema module generated from the document. In documentation mode, however, an ODD
      processor will output the schema declarations corresponding with a specification element at the point in
      the text where they are encountered, provided that they are contained by a <gi
      >specGrp</gi> element,
      <!--. It will usually be convenient to group such declarations
together in some kind of logical sequence using the <gi>specGrp</gi>
element -->
      as discussed in the previous section. An ODD processor will also associate all declarations found with
      the nominated module, thus including them within the schema code generated for that module, and it will
      also generate a full reference description for the object concerned in a catalogue of markup objects.
      These latter two actions always occur irrespective of whether or not the declaration is included in a
        <gi>specGrp</gi>.</p>
    <specGrp xml:id="TDSG3" n="Specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroSpec.xml"
      />
    </specGrp>
  </div>
  <div type="div3" xml:id="TDcrystalsCE">
    <head>Common Elements</head>
    <p
    >This section discusses the child elements common to all of the specification elements; some of these
      are defined in the core module (<ptr
        target="#COHTG"
      />). These child elements are used to specify the
      naming, description, exemplification, and classification of the specification elements.</p>
    <div type="div4" xml:id="TDcrystalsCEdc">
      <head>Description of Components</head>
      <p>
        <specList>
          <specDesc key="gloss" />
          <specDesc key="desc" />
          <specDesc key="equiv" atts="uri filter name predicate" />
          <specDesc key="altIdent" />
          <specDesc key="listRef" />
          <specDesc key="remarks" />
        </specList>
      </p>
      <p>The <gi
        >gloss</gi> element may be used to provide a brief explanation for the name of the object if
        this is not self-explanatory. For example, the specification for the element <gi
        >ab</gi> used to mark
        arbitrary blocks of text begins as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-gu"
        ><elementSpec module="linking" ident="ab">
            <gloss>anonymous block</gloss>
            <!--... -->
          </elementSpec></egXML>
         A <gi
        >gloss</gi> may also be supplied for an attribute name or an attribute value in similar
        circumstances:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-vf"
        ><valList type="open">
            <valItem ident="susp">
              <gloss>suspension</gloss>
              <desc
              >the abbreviation provides the first letter(s) of the word or phrase, omitting the
                remainder.</desc>
            </valItem>
            <valItem ident="contr">
              <gloss>contraction</gloss>
              <desc>the abbreviation omits some letter(s) in the middle.</desc>
            </valItem>
            <!--...-->
          </valList></egXML>
      </p>
      <p>Note that the <gi
        >gloss</gi> element is needed to explain the significance of the identifier for an
        item only when this is not apparent, for example because it is abbreviated, as in the above example.
        It should not be used to provide a full description of the intended meaning (this is the function of
        the <gi
        >desc</gi> element), nor to comment on equivalent values in other schemes (this is the purpose
        of the <gi
        >equiv</gi> element), nor to provide alternative versions of the <att
        >ident</att> attribute
        value in other languages (this is the purpose of the <gi
        >altIdent</gi> element).</p>
      <p>The contents of the <gi
        >desc</gi> element provide a brief characterization of the intended function
        of the object being documented in a form that permits its quotation out of context, as in the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ly"
        ><elementSpec module="core" ident="foreign">
            <!--... -->
            <desc
              xml:lang="en"
              versionDate="2007-07-21"
            >identifies a word or phrase as belonging to some
              language other than that of the surrounding text. </desc>
            <!--... -->
          </elementSpec></egXML>
         By convention, a <gi
        >desc</gi> element begins with a verb such as <mentioned
        >contains</mentioned>,
          <mentioned>indicates</mentioned>, <mentioned
        >specifies</mentioned>, etc. and contains a single
        clause.</p>
        <p>Both the <gi>gloss</gi> and <gi>desc</gi> elements (in
        addition to <gi>exemplum</gi>, <gi>remarks</gi>, and
        <gi>valDesc</gi>) are members of <ident
          type="class"
        >att.translatable</ident>, and thus carry the
        <att>versionDate</att> attributre. Where specifications are
        supplied in multiple languages, these elements may be repeated
        as often as needed. Each such element should carry both an
        <att>xml:lang</att> and a <att>versionDate</att> attribute to
        indicate the language used and the date on which the
        translated text was last checked against its source.</p>
        <xi:include href="../../Specs/att.translatable.xml" />
      <p>The <gi
        >equiv</gi> element is used to document equivalencies between the concept represented by this
        object and the same concept as described in other schemes or ontologies. The <att
        >uri</att> attribute
        is used to supply a pointer to some location where such external concepts are defined. For example, to
        indicate that the TEI <gi
        >death</gi> element corresponds to the concept defined by the CIDOC CRM
        category E69, the declaration for the former might begin as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-jz"
          source="#UND"
        >
          <elementSpec module="namesdates" ident="death">
            <equiv name="E69" uri="http://cidoc.ics.forth.gr/" />
            <desc><!--... --></desc>
          </elementSpec>
        </egXML>
      </p>
      <p>The <gi
        >equiv</gi> element may also be used to map newly-defined elements onto existing constructs in
        the TEI, using the <att>filter</att> and <att
        >name</att> attributes to point to an implementation of
        the mapping. This is useful when a TEI customization (see <ptr
          target="#MD"
        />) defines
          <soCalled
        >shortcuts</soCalled> for convenience of data entry or markup readability. For example,
        suppose that in some TEI customization an element <gi
          scheme="imaginary"
        >bo</gi> has been defined
        which is conceptually equivalent to the standard markup construct <tag
        >hi rend='bold'</tag>. The
        following declarations would additionally indicate that instances of the <gi
          scheme="imaginary"
        >bo</gi> element can be converted to canonical TEI by obtaining a filter from the URI specified, and
        running the procedure with the name <ident>bold</ident>. The <att
        >mimeType</att> attribute specifies
        the language (in this case XSL) in which the filter is written:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-mf"
        >
          <elementSpec ident="bo" ns="http://www.example.com/ns/nonTEI">
            <equiv
              filter="http://www.example.com/equiv-filter.xsl"
              mimeType="text/xsl"
              name="bold"
            />
            <gloss>bold</gloss>
            <desc
            >contains a sequence of characters rendered in a bold face.</desc>
            <!-- ... -->
          </elementSpec>
        </egXML>
      </p>
      <p>The <gi
        >altIdent</gi> element is used to provide an alternative name for an object, for example using
        a different natural language. Thus, the following might be used to indicate that the <gi
        >abbr</gi>
        element should be identified using the German word <foreign
        >Abkürzung</foreign>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-aq"
          xml:lang="de"
        ><elementSpec ident="abbr" mode="change">
            <altIdent xml:lang="de">Abkürzung</altIdent>
            <!--...--></elementSpec></egXML>
         In the same way, the following specification for the <gi
        >graphic</gi> element indicates that the
        attribute <att
        >url</att> may also be referred to using the alternate identifier <ident
        >href</ident>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ic"
          xml:lang="und"
        ><elementSpec ident="graphic" mode="change">
            <attList>
              <attDef mode="change" ident="url">
                <altIdent>href</altIdent>
              </attDef>
              <!-- ... -->
            </attList>
          </elementSpec>
        </egXML>
      </p>
      <p>By default, the <gi
        >altIdent</gi> of a component is identical to the value of its <att
        >ident</att>
        attribute.</p>
      <p>The <gi
        >remarks</gi> element contains any additional commentary about how the item concerned may be
        used, details of implementation-related issues, suggestions for other ways of treating related
        information etc., as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-su"
        ><elementSpec module="core" ident="foreign">
            <!--... -->
            <remarks>
              <p
              >This element is intended for use only where no other element is available to mark the phrase
                or words concerned. The global <att
                >xml:lang</att> attribute should be used in preference to
                this element where it is intended to mark the language of the whole of some text element.</p>
              <p>The <gi
                >distinct</gi> element may be used to identify phrases belonging to sublanguages or
                registers not generally regarded as true languages.</p>
            </remarks>
            <!--... -->
          </elementSpec></egXML>
      </p>
      <p
      > A specification element will usually conclude with a list of references, each tagged using the
        standard <gi>ptr</gi> element, and grouped together into a <gi
        >listRef</gi> element: in the case of
        the <gi>foreign</gi> element discussed above, the list is as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-wm"
          xml:lang="und"
          source="#UND"
        >
          <listRef>
            <ptr target="#COHQHF" />
          </listRef>
        </egXML>
         where the value <val
        >COHQF</val> is the identifier of the section in these Guidelines where this
        element is fully documented.</p>
    </div>
    <div type="div4" xml:id="TDeg">
      <head>Exemplification of Components</head>
      <p>
        <specList>
          <specDesc key="exemplum" />
          <specDesc key="eg" />
          <specDesc key="egXML" atts="valid source" />
        </specList>
      </p>
      <p>The <gi
        >exemplum</gi> element is used to combine a single illustrative example with an optional
        paragraph of commentary following or preceding it. The illustrative example itself may be marked up
        using either the <gi>eg</gi> or the <gi>egXML</gi> element.</p>
      <p>The <att
        >source</att> attribute may be used on either element to indicate the source from which an
        example is taken, typically by means of a pointer to an entry in an associated bibliography, as in the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDeg-egXML-bv"
          xml:lang="fr"
        >
  &lt;exemplum versionDate="2008-04-06" xml:lang="fr"&gt;
  &lt;p&gt;L'element &lt;gi&gt;foreign&lt;/gi&gt; s'applique également aux termes considerés étrangers.&lt;/p&gt;
    &lt;egXML xmlns="http://www.tei-c.org/ns/Examples" source="#fr-ex-Queneau_Journ"&gt;
      &lt;p&gt;Pendant ce temps-là, dans le bureau du rez- de-chaussée, les secrétaires faisaient du
        &lt;foreign xml:lang="en"&gt;hulla-hoop&lt;/foreign&gt;.&lt;/p&gt;
    &lt;/egXML&gt;
  &lt;/exemplum&gt;
</egXML>
      </p>
      <p>When, as here, an example contains valid XML markup, the <gi
        >egXML</gi> element should be used. In
        such a case, it will clearly be necessary to distinguish the markup within the example from the markup
        of the document itself. In an XML environment, this is easily done by using a different name space for
        the content of the <gi>egXML</gi> element. For example:
        <eg
          xml:space="preserve"
        ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This <term>recursion</term> is 
  giving me a headache.</egXML></p>]]></eg></p>
      <p>Alternatively, the XML tagging within an example may be <soCalled
        >escaped</soCalled>, either by using
        entity references to represent the opening angle bracket, or by wrapping the whole example in a CDATA
        marked section: <eg
          xml:space="preserve"
        ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This &lt;term&gt;recursion&lt;/term&gt; is 
  giving me a headache.</egXML></p>]]></eg> or, equivalently:
        <eg
          xml:space="preserve"
        ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
  This <term>recursion</term> is 
  giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
        However, escaping the markup in this way will make it impossible to validate, and should therefore
        generally be avoided.</p>
      <p
      >If the XML contained in an example is not well-formed then it must either be enclosed in a CDATA
        marked section, or <soCalled
        >escaped</soCalled> as above: this applies whether the <gi>eg</gi> or
          <gi>egXML</gi> is used. The <att>valid</att> attribute on <gi
        >egXML</gi> may be used to indicate the
        XML validity of the example with respect to some schema, as being valid, invalid, or feasibly valid.</p>
      <p>The <gi
        >egXML</gi> element should not be used to tag non-XML examples: the general purpose
          <gi>eg</gi> or <gi
        >q</gi> elements should be used for such purposes.</p>
    </div>
    <div type="div4" xml:id="TDcrystalsCEcl">
      <head>Classification of Components</head>
      <p>In the TEI scheme elements are assigned to one or more <term
        >classes</term>, which may themselves
        have subclasses. The following elements are used to indicate class membership: <specList
        >
          <specDesc key="classes" />
          <specDesc key="memberOf" atts="key" />
        </specList>
      </p>
      <p>The <gi>classes</gi> element appears within either the <gi
        >elementSpec</gi> or <gi>classSpec</gi>
        element. It specifies the classes of which the element or class concerned is a member by means of one
        or more <gi
        >memberOf</gi> child elements. Each such element references a class by means of its
          <att>key</att> attribute. Classes themselves are defined by the <gi
        >classSpec</gi> element described
        in section <ptr target="#TDCLA" /> below.</p>
      <p>For example, to show that the element <gi
        >gi</gi> is a member of the class <ident
          type="class"
        >model.phrase.xml</ident>, the <gi
        >elementSpec</gi> which documents this element contains the
        following <gi>classes</gi> element:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEcl-egXML-tu"
          xml:lang="und"
          source="#UND"
        ><classes>
            <memberOf key="model.phrase.xml" />
          </classes>
        </egXML>
      </p>
      <specGrp xml:id="TDSG4" n="Common specification elements">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/remarks.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/listRef.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/exemplum.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/classes.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/memberOf.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/equiv.xml"
        />
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/altIdent.xml"
        />
      </specGrp>
    </div>
  </div>
  <div type="div3" xml:id="TDTAG">
    <head>Element Specifications</head>
    <p>The <gi>elementSpec</gi> element is used to document an element
    type, together with its associated attributes. In addition to the
    elements listed above, it may contain the following subcomponents:
    <specList>
        <specDesc key="content" atts="autoPrefix" />
        <specDesc key="constraintSpec" atts="scheme" />
        <specDesc key="attList" atts="org" />
        <specDesc key="model" atts="behaviour" />
      </specList>
    </p>
    <p>These subcomponents are discussed in the following sections.</p>
    <div xml:id="DEFCON">
      <head>Defining Content Models</head>
      <p>As described in <ptr target="#SG132" /> and <ptr
          target="#SG143"
        />, the <term>content</term> of the element being
      defined — that is, what elements are allowed inside it, and in
      what order they are permitted — is described by its
      <term>content model</term>. The content model is defined by the
      <gi>content</gi> child of <gi>elementSpec</gi>. There are three
      distinctly different ways of specifying a content model:
      <list rend="bulleted">
        <item>The content model can be described using TEI elements
        defined by this chapter, as discussed in <ptr
              target="#DEFCONTEI"
            /> immediately below. Two such TEI elements
        that may be used to define a content model are
        <gi>dataRef</gi> and <gi>valList</gi>. But because these are
        most often used to define attribute values, they are discussed
        separately near the beginning and towards the end of <ptr
              target="#TDATTvs"
            />, respectively.</item>
        <item>Alternatively, and primarily for backwards
        compatibility, the content model may be expressed using a
        RELAX NG pattern. This is discussed in <ptr
              target="#TDTAGCONT"
            />, below.</item>
        <item>Lastly, content models may be expressed using a schema
        language other than TEI or RELAX NG, but no further
        recommendations on doing so are provided by these
        Guidelines.</item>
      </list></p>
      <div xml:id="DEFCONTEI">
        <head>Defining Content Models: TEI</head>
        <p>In the simplest case, the content model of an element may
        be expressed using a single <gi>empty</gi> element as the only
        child of <gi>content</gi>. This describes the element being
        defined as <term>empty</term>, meaning a valid instance of
        said element can not have any content.<note place="bottom">It
        would still be allowed to contain comments or processing
        instructions, as these are not considered part of the content
        model.</note>
        <specList>
          <specDesc key="empty" />
        </specList>
      </p>
      <p>More commonly, one or more of the following elements are used
      to define a content model:
      <specList>
        <specDesc key="elementRef" />
        <specDesc key="anyElement" />
        <specDesc key="classRef" />
        <specDesc key="macroRef" />
      </specList>
      </p>
      <p>An <gi>elementRef</gi> provides the name of an element which
      may appear at a certain point in a content model. An
      <gi>anyElement</gi> also asserts that an element may appear at a
      certain point in a content model, but rather than providing the
      name of a particular element type that may appear, any element
      regardless of its name may appear (and may have any attributes).
      A <gi>classRef</gi> provides the name of a model class, members
      of which may appear at a certain point in content model.<note
            place="bottom"
          >The <gi>classRef</gi> element may be used to
      refer to attribute classes, but this should not be done within a
      <gi>content</gi>.</note> A <gi>macroRef</gi> provides the name
      of a predefined macro, the expansion of which is to be inserted
      at a certain point in a content model.</p>
      <p>These three elements are all members of an attribute class
      which provides attributes that further modify their significance
      as follows:
      <specList>
        <specDesc key="att.repeatable" atts="minOccurs maxOccurs" />
      </specList>
      </p>
      <p>Additionally, three wrapper elements are provided to indicate
      whether the components listed as their children form a sequence,
      an alternation, or are interleaved:
      <specList>
        <specDesc key="sequence" />
        <specDesc key="alternate" />
        <specDesc key="interleave" />
      </specList>
      Note, however, that current ODD processing software will
      not be able to convert a content model that uses <gi>interleave</gi>
      to a DTD. These <title>Guidelines</title> recommend against
      using <gi>interleave</gi> when generating XSD schemas, as not
      all cases of interleave can be expressed in XSD (especially
      those that are likely to be the most useful).</p>
      <p>These three wrapper elements are also members of <ident
            type="class"
          >att.repeatable</ident>. References listed as
      children of <gi>sequence</gi> must appear in the order and
      cardinality specified whereas references listed as children
      of <gi>interleave</gi> may appear in any order. Only one of the 
      references listed as children of <gi
          >alternate</gi> may appear, although the
      cardinality of the <gi>alternate</gi> itself applies. Thus the
      following fanciful content model permits either any number of
      <gi>ptr</gi> elements (except zero) or any number of
      <gi>ref</gi> elements (except zero); at least one element must
      be present, but having both a <gi>ptr</gi> and a <gi>ref</gi> would be
      invalid.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-hd"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <elementRef key="ptr" minOccurs="1" maxOccurs="unbounded" />
            <elementRef key="ref" minOccurs="1" maxOccurs="unbounded" />
          </alternate>
        </content>
      </egXML>
      However, the following content model permits any number of
      either <gi>ptr</gi> or <gi>ref</gi> elements (except zero); one
      element must be present, and having both <gi>ptr</gi> elements
      and <gi>ref</gi> elements (even intermixed) would be valid.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-em"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate minOccurs="1" maxOccurs="unbounded">
            <elementRef key="ptr" />
            <elementRef key="ref" />
          </alternate>
        </content>
      </egXML>
      </p>
      <p>The <gi>sequence</gi>, <gi>alternate</gi>, and <gi>interleave</gi>
      elements may be used in combination with great expressive power. For example, in
      the following example, which might be imagined as a clean
      replacement for the content of the <gi>choice</gi> element, one
      and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or
      <gi>abbr</gi> and <gi>expan</gi> is allowed, in each case only
      in the order specified.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <sequence>
              <elementRef key="sic" />
              <elementRef key="corr" />
            </sequence>
            <sequence>
              <elementRef key="orig" />
              <elementRef key="reg" />
            </sequence>
            <sequence>
              <elementRef key="abbr" />
              <elementRef key="expan" />
            </sequence>
          </alternate>
        </content>
      </egXML>
      In the above example, the alternation of element pairs must be
      encoded in the order specified (for example, <gi>sic</gi> and then
      <gi>corr</gi>). In the next example, which also might be
      imagined as a clean replacement for the content of the
      <gi>choice</gi> element, this restriction is removed. That is,
      one and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or <gi>abbr</gi>
      and <gi>expan</gi> is allowed, but in each case the members
      of the pair may occur in either order.
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <interleave>
              <elementRef key="sic" />
              <elementRef key="corr" />
            </interleave>
            <interleave>
              <elementRef key="orig" />
              <elementRef key="reg" />
            </interleave>
            <interleave>
              <elementRef key="abbr" />
              <elementRef key="expan" />
            </interleave>
          </alternate>
        </content>
      </egXML>
      </p>
      <p>This next example, which might be imagined as a
      clean replacement for the content of the <gi>person</gi>
      element, declares that the element must contain one
      <gi>persName</gi> element, either both <gi>birth</gi> and
      <gi>death</gi> elements (in that order) or a single
      <gi>floruit</gi> element, and one <gi>note</gi> element in any
      order:
        <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE"
          >
          <content>
            <interleave>
              <elementRef key="persName" />
              <alternate minOccurs="0" maxOccurs="1">
                <sequence>
                  <elementRef key="birth" />
                  <elementRef key="death" />
                </sequence>
                <elementRef key="floruit" />
              </alternate>
              <elementRef key="note" />
            </interleave>
          </content>
        </egXML>
      In the following example, which might be imagined as a clean
      replacement for the content of the <gi>address</gi> element, the
      encoder is given a choice of either:
      <list>
        <item>a single <gi>street</gi> followed by a single
        <gi>placeName</gi> followed by a single <gi>postCode</gi>
        followed by an optional <gi>country</gi>, or</item>
        <item>2, 3, or 4
        <gi>addrLine</gi> elements.</item>
      </list>
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-lm"
            xml:lang="und"
            source="#NONE"
          >
        <content>
          <alternate>
            <sequence>
              <elementRef key="street" />
              <elementRef key="placeName" />
              <elementRef key="postCode" />
              <elementRef key="country" minOccurs="0" maxOccurs="1" />
            </sequence>
            <elementRef key="addrLine" minOccurs="2" maxOccurs="4" />
          </alternate>
        </content>
      </egXML>
      </p>
      <p>In addition to expressing where certain elements, members of
      a class of elements, or constructs matching a predefined macro
      may occur inside an element, a content model may permit a string
      of zero or more Unicode characters to occur at a certain point
      in the content model. This is indicated by supplying the element
      <gi>textNode</gi> within the <gi>content</gi> element.
      <specList>
        <specDesc key="textNode" />
      </specList>
      If nothing but a <gi>textNode</gi> element is present inside a
      <gi>content</gi> element, valid instances of the element being
      defined may contain a sequence of zero or more Unicode
      characters, but may not contain any elements.<note
            place="bottom"
          >This content model is not used very often in the
      TEI scheme. Because only Unicode characters are permitted, there
      is no way to record characters that are not (yet) represented in
      Unicode. Thus in TEI instead of <gi>textNode</gi> we often use a
      reference to <ident type="macro">macro.xtext</ident> which
      permits both Unicode characters and the <gi>g</gi>
      element.</note></p>
    </div>
    <div xml:id="TDTAGCONT">
      <head>Defining Content Models: RELAX NG</head>
      <p>Element content models may also be defined using RELAX NG
      patterns. Here is a very simple example
      <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-sj"
            xml:lang="und"
            source="#UND"
          ><content>
        <rng:text />
      </content>
      </egXML>
      The element within whose specification element this
      <gi>content</gi> element appears will have a content model which
      is expressed in RELAX NG as <code>text</code>, using the RELAX
      NG namespace. This model will be copied unchanged to the output
      when RELAX NG schemas are being generated. When an XML DTD is
      being generated, an equivalent declaration (in this case
      <code>(#PCDATA)</code>) will be output.</p>
      <p>Here is a more complex example:
        <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-qx"
            xml:lang="und"
            source="#UND"
          ><content>
            <rng:group>
              <rng:ref name="fileDesc" />
              <rng:zeroOrMore>
                <rng:ref name="model.teiHeaderPart" />
              </rng:zeroOrMore>
              <rng:optional>
                <rng:ref name="revisionDesc" />
              </rng:optional>
            </rng:group>
          </content>
        </egXML>
         This is the content model for the <gi
          >teiHeader</gi> element, expressed in the RELAX NG syntax, which
        again is copied unchanged to the output during schema generation. The equivalent DTD notation
        generated from this is <code
          >(fileDesc, (%model.teiHeaderPart;)*, revisionDesc?)</code>.</p>
      <p
        >The RELAX NG language does not formally distinguish element names, attribute names, class names, or
        macro names: all names are patterns which are handled in the same way, as the above example shows.
        Within the TEI scheme, however, different naming conventions are used to distinguish amongst the
        objects being named. Unqualified names (<code>fileDesc</code>, <code
          >revisionDesc</code>) are always
        element names. Names prefixed with <code>model.</code> or <code
          >att.</code> (e.g. <ident
            type="class"
          >model.teiHeaderPart</ident> and <ident
            type="class"
          >att.typed</ident>) are always class names. In
        DTD language, classes are represented by parameter entities (<code
          >%model.teiHeaderPart;</code> in the
        above example); see further <ptr target="#ST" />.</p>
      <p
        >The RELAX NG pattern names generated by an ODD processor by default include a special prefix, the
        default value for which is set using the <att
          >prefix</att> attribute on <gi>schemaSpec</gi>.
        <!--or
<gi>moduleSpec</gi> as appropriate. --> The purpose of this is to ensure that the pattern name
        generated is uniquely identified as belonging to a particular schema, and thus avoid name clashes. For
        example, in a RELAX NG schema combining the TEI element <gi
          >ident</gi> with another element called
          <gi
          >ident</gi> from some other vocabulary, the former will be defined by a pattern called
          <code>TEI_ident</code> rather than simply <code
          >ident</code>. Most of the time, this behaviour is
        entirely transparent to the user; the one occasion when it is not will be where a content model
        (expressed using RELAX NG syntax) needs explicitly to reference either the TEI <gi
          >ident</gi> or the
        other one. In such a situation, the <att
          >autoPrefix</att> attribute on <gi>content</gi> may be used.
        For example, suppose that we wish to define a content model for <gi
          >term</gi> which permits either a
        TEI <gi>ident</gi> or the <gi
          >ident</gi> defined by some other vocabulary. A suitable content model
        would be generated from the following <gi>content</gi> element:
        <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-ww"
            xml:lang="und"
            source="#UND"
          ><content autoPrefix="false">
            <rng:choice>
              <rng:ref name="TEI_ident" />
              <rng:ref name="ident" />
            </rng:choice></content>
        </egXML>
      </p>
    </div>
    </div>
    <div xml:id="TDTAGCONS">
      <head>Additional Constraints</head>
      <p>In addition to the <gi>content</gi> element, a set of general <gi
        >constraintSpec</gi> elements can be
        used to express rules about the validity of an element. Like some other specification elements, they
        are identifiable (using the <att
        >ident</att> attribute) in order that a TEI customization may
        override, delete, or change them individually. Each <gi
        >constraintSpec</gi> can be expressed in any
        notation which is found useful; the notation used must be recorded using the <att
        >scheme</att>
        attribute.</p>
      <p>Schematron is an ISO standard (<ref
          target="#ISO-19757-3"
        >ISO/IEC 19757-3:2006</ref>) that defines a
        simple XML vocabulary for an <soCalled
        >assertion language</soCalled> which provides a powerful way of
        expressing constraints on the content of any XML document in addition to those provided by other
        schema languages. Such constraints can be embedded within a TEI schema specification — including
        a TEI customization specification — using the methods exemplified in this chapter.<note
          place="bottom"
        >Indeed, these <title
          >Guidelines</title> themselves include many additional constraints
        which are expressed in the ISO Schematron language using this mechanism. A conformant TEI document
        should respect these constraints, although automatic validation of them may not be possible for all
        processors.</note>
        An ODD processor will typically process any <gi
        >constraintSpec</gi> elements in a TEI
        specification whose <att
        >scheme</att> attribute indicates that they are expressed in Schematron to
        create an ISO Schematron schema which may be used to validate document instances. The ISO Schematron
        schema may be a free-standing document, or may be embedded in the RELAX NG schema output of the ODD
        processor.</p>
      <p
      >Constraints are generally used to model local rules which may be outside the scope of the target
        schema language. For example, in earlier versions of these Guidelines several constraints on the usage
        of the attributes of the TEI element <gi
        >relation</gi> were expressed informally as follows: <q>only
          one of the attributes <att>active</att> and <att
          >mutual</att> may be supplied; the attribute
          <att>passive</att> may be supplied only if the attribute <att
          >active</att> is supplied.</q>. In the
        current version of the Guidelines, constraint specifications expressed as Schematron rules have been
        added, as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ah"
        >
          <constraintSpec ident="ref-or-key-or-name" scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:assert
                  test="@ref or @key or @name"
                >One of the attributes @name, @ref, or @key must be supplied.</sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec ident="active-mutual" scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report
                  test="@active and @mutual"
                >Only one of the attributes @active and @mutual may be supplied.</sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec ident="active-passive" scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report
                  test="@passive and not(@active)"
                >the attribute @passive may be supplied only if the attribute @active is supplied.</sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>Note that the <q>tei:</q> prefix needs to be bound to the TEI
      namespace using the Schematron language <gi
          scheme="Schematron"
        >ns</gi> element. This can be done using the
      <gi>constraintDecl</gi> element, which may appear in either the
      <gi>encodingDesc</gi> or <gi>schemaSpec</gi> element. A
      <gi>constraintDecl</gi> contains declarations specific to all
      the <gi>constraintSpec</gi> elements in the current TEI document
      whose <att>scheme</att> matches that of the
      <gi>constraintDecl</gi>.
        <egXML xmlns="http://www.tei-c.org/ns/Examples" source="#NONE">
          <constraintDecl scheme="schematron" queryBinding="xslt3">
            <sch:ns prefix="tei" uri="http://www.tei-c.org/ns/1.0" />
            <sch:ns prefix="xi" uri="http://www.w3.org/2001/XInclude" />
            <sch:let
              name="edition"
              value="substring-before( /*/tei:teiHeader//tei:editionStmt/tei:edition/@n, '.')"
            />
            <sch:let
              name="uses_old_encoding"
              value="$edition cast as xs:integer lt 3"
            />
          </constraintDecl>
        </egXML>
      In this example the Schematron query language binding is set (to
      <val>xslt3</val>) for use by a Schematron processor, two
      namespace prefixes are bound to namespace URIs for later use within
      <gi>constraint</gi> elements, and the
      <code>$uses_old_encoding</code> variable is set (to either
      <code>true()</code> or <code>false()</code>) so that Schematron
      assertions elsewhere in the TEI document can easily test whether
      the edition number of the document being checked is 3 or more. (Presumably
      in this project there are minor encoding differences between the older
      and newer editions which do not merit an entirely different
      schema, but do merit the occasional different constraint.)</p>
      <p>The following two examples are written presuming that the
      <gi>constraintDecl</gi> above is in force, that is that the
      Schematron processor will use an <val>xslt3</val> binding, that
      <q>tei:</q> is bound to the TEI namespace, that <q>xi:</q> is
      bound to the XInclude namespace, and that the variable
      <code>$uses_old_encoding</code> is defined as a boolean. The
      first example models the constraint that a TEI <gi>div</gi> must
      contain either no subdivisions or at least two of them, with the
      added complication that larger subdivisions are provided as
      separate <name>sect<emph>NN</emph>.xml</name> files read in
      using XInclude:
        <egXML xmlns="http://www.tei-c.org/ns/Examples">
          <constraintSpec ident="subclauses" scheme="schematron">
            <constraint>
              <sch:rule context="tei:div">
                <sch:report
                  test="count( tei:div | xi:include[ contains( @href, 'sect') ] ) eq 1"
                >If it contains any
                subdivisions, a division must contain at least two of them.</sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      The second example demonstrates that Schematron rules are also useful
      where an application needs to enforce rules on attribute values,
      in this case checking that various types of <gi>title</gi> are provided
      in the TEI header:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ew"
        >
          <constraintSpec ident="introtitle" scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader">
                <sch:assert
                  test="tei:fileDesc/tei:titleStmt/tei:title[@type='introductory']"
                >
                  An introductory component of the title is expected.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
          <constraintSpec ident="maintitle" scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader[ $uses_old_encoding ]">
                <sch:assert
                  test="tei:fileDesc/tei:titleStmt/tei:title[@type eq 'main']"
                >
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
              <sch:rule context="tei:teiHeader[ not( $uses_old_encoding ) ]">
                <sch:assert
                  test="tei:fileDesc/tei:titleStmt/tei:title[ not( @type eq 'sub' ) ]"
                >
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p
      >As a further example, Schematron may be used to enforce rules applicable to a TEI document which is
        going to be rendered into accessible HTML, for example to check that some sort of content is available
        from which the <att scheme="HTML">alt</att> attribute of an HTML <gi
          scheme="HTML"
        >img</gi> can be
        created:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-wn"
        >
          <constraintSpec ident="alt" scheme="schematron">
            <constraint>
              <sch:pattern id="altTags">
                <sch:rule context="tei:figure">
                  <sch:assert test="tei:figDesc or tei:head">
                    You should provide information in a &lt;figure> from
                    which we can construct an @alt attribute in HTML.
                  </sch:assert>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
         Schematron rules can also be used to enforce other HTML accessibility rules about tables; note here
        the use of a report and an assertion within one pattern:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ym"
        >
          <constraintSpec ident="tables" scheme="schematron">
            <constraint>
              <sch:pattern id="Tables">
                <sch:rule context="tei:table">
                  <sch:assert
                    test="tei:head"
                  >A &lt;table&gt; should have a caption, using a &lt;head&gt; element.</sch:assert>
                  <sch:report
                    test="parent::tei:body"
                  >Do not use tables to lay out the document body.</sch:report>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>Constraints can be expressed using any convenient language.
      The following example uses a pattern matching language called
      SPITBOL to express the requirement that title and author should
      be different. 
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-gy"
        >
          <constraintSpec ident="title_ne_author" scheme="SPITBOL">
            <constraint
            > (output = leq(title,author) "title and author cannot be the same") </constraint>
          </constraintSpec>
        </egXML>
        Note that the value of <att>scheme</att> is
        <val>SPITBOL</val>. In order to properly constrain and
        document the values of <att>scheme</att> used in their
        customization file, a project may wish to create a
        customization that (among other things) adds and explains this
        value for use in validating their customization file. Thus
        using schemes other than those provided for by the TEI
        (currently only <val>schematron</val>) may require somewhat
        more effort when creating a customization file. Such private
        schemes will generally be even more problematic on
        implementation of the constraints themselves, as it may
        require significant programming work. The TEI only provides
        this capability for the suggested value
        (<val>schematron</val>).</p>
    </div>
    <div type="div3" xml:id="TDATT">
      <head>Attribute List Specification</head>
      <p>The <gi
        >attList</gi> element is used to document information about a collection of attributes, either
        within an <gi>elementSpec</gi>, or within a <gi
        >classSpec</gi>. An attribute list can be organized
        either as a group of attribute definitions, all of which are understood to be available, or as a
        choice of attribute definitions, of which only one is understood to be available. An attribute list
        may thus contain nested attribute lists.</p>
      <p>The attribute <att>org</att> is used to indicate whether its child <gi
        >attDef</gi> elements are all
        to be made available, or whether only one of them may be used. For example, the attribute list for the
        element <gi
        >moduleRef</gi> contains a nested attribute list to indicate that either the
          <att>include</att> or the <att
        >except</att> attribute may be supplied, but not both:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDATT-egXML-op"
          xml:lang="und"
          valid="feasible"
          source="#UND"
        ><attList>
            <!-- other attribute definitions here -->
            <attList org="choice">
              <attDef ident="include">
                <!-- definition for the include attribute -->
              </attDef>
              <attDef ident="except">
                <!-- definition for the except attribute -->
              </attDef>
            </attList>
          </attList>
        </egXML>
      </p>
      <p>The <gi
        >attDef</gi> element is used to document a single attribute, using an appropriate selection
        from the common elements already mentioned and the following <!--which are specific to attributes-->: <specList
        >
          <specDesc key="attDef" atts="usage" />
          <specDesc key="datatype" atts="minOccurs maxOccurs" />
          <specDesc key="dataRef" />
          <specDesc key="defaultVal" />
          <specDesc key="valDesc" />
          <specDesc key="valList" />
          <specDesc key="valItem" />
        </specList>
      </p>
      <p>The <gi>attList</gi> within an <gi
        >elementSpec</gi> is used to specify only the attributes which are
        specific to that particular element. Instances of the element may carry other attributes which are
        declared by the classes of which the element is a member. These extra attributes, which are shared by
        other elements, or by all elements, are specified by an <gi
        >attList</gi> contained within a
          <gi>classSpec</gi> element, as described in section <ptr
          target="#TDCLA"
        /> below.</p>
      <div type="div4" xml:id="TD-datatypes">
        <head>Datatypes</head>
        <p>The <soCalled
          >datatype</soCalled> (i.e. the kind of value) for an attribute may be specified using
          the elements <gi>datatype</gi> and <gi
          >dataRef</gi>. A datatype may be defined in any of the
          following three ways: <list>
            <item
            >by reference to an existing TEI datatype definition, itself defined by a <gi
              >dataSpec</gi>;</item>
            <item>by use of its name in <ref target="#XSD2">XML Schema
            Part 2: Datatypes Second Edition</ref>, the widely used
            datatype library maintained by the W3C as part of
            the definition of its schema language;</item>
            <item
            >by referencing its URI within some other datatype library.</item>
          </list> The TEI defines a number of datatypes, each with an identifier beginning
            <code
          >teidata.</code>, which are used in preference to the datatypes available natively from a
          target schema such as RELAX NG or W3C Schema since the facilities provided by different schema
          languages vary so widely. The TEI datatypes available are described in section <ptr
            target="#DTYPES"
          /> above. Note that each is, of necessity, mapped eventually to an externally defined datatype such
          as W3C Schema's <ident>text</ident> or <ident
          >name</ident>, possibly combined to give more
          expressivity, or constrained to a particular defined usage.</p>
        <p>It is possible to reference a W3C schema datatype directly using <att
          >name</att>. In this case, 
          the child <gi>dataFacet</gi> can be used instead of <att
          >restriction</att> to set W3C schema compliant 
          restrictions on the datatype. A <gi
          >dataFacet</gi> is particularly useful for restrictions that can be difficult to impose and to read as a 
          regular expression pattern. 
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-wq"
            source="#UND"
          ><dataRef name="decimal">
            <dataFacet name="maxInclusive" value="360.0" />
            <dataFacet name="minInclusive" value="-360.0" />
            </dataRef></egXML>   
        Note that restrictions are either expressed with <att
          >restriction</att> or <gi>dataFacet</gi>, never both.</p>
        <p>A datatype may be used to constrain the textual content of
        an element, rather than the value of an attribute. But because
        they are intended for use in defining ranges of attribute
        values, datatypes may not contain elements or attributes.</p>
        <p>The attributes <att>minOccurs</att> and
        <att>maxOccurs</att> are available for the case where an
        attribute may take more than one value of the type
        specified. For example, the <att>columns</att> attribute of
        the <gi>layout</gi> element can have one or two non-negative
        integers as its value:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-vm"
          >
            <attDef ident="columns">
              <gloss xml:lang="en" versionDate="2007-06-12">columns</gloss>
              <desc
                versionDate="2005-01-14"
                xml:lang="en"
              >specifies the number of columns per page</desc>
              <datatype minOccurs="1" maxOccurs="2">
                <dataRef key="teidata.count" />
              </datatype>
              <remarks xml:lang="en" versionDate="2017-07-09">
                <p>If a single number is given, all pages referenced
                have this number of columns. If two numbers are given,
                the number of columns per page varies between the
                values supplied. Where <att>columns</att> is omitted
                the number is assumed to be <val>1</val>.</p>
              </remarks>
            </attDef>
          </egXML>
           indicating that the <att
          >target</att> attribute may take any number of values, each being of the
          same datatype, namely the TEI data specification <ident
          >teidata.pointer</ident>. As is usual in XML,
          multiple values for a single attribute are separated by one or more white space characters. Hence,
          values such as <code>#a #b #c</code> or <code
          ><![CDATA[http://example.org
            http://www.tei-c.org/index.xml]]></code> may be supplied.
          <!-- add discussion of string vs multiple tokens? -->
        </p>
      </div>
      <div type="div4" xml:id="TDATTvs">
        <head>Value Specification</head>
        <p>The <gi
          >valDesc</gi> element may be used to describe constraints on data content in an informal
          way: for example
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-hn"
          ><valDesc>must point to another <gi>align</gi>
              element logically preceding this one.</valDesc></egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-yt"
          ><valDesc>Values should be Library of Congress
              subject headings.</valDesc></egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-dn"
          ><valDesc>A bookseller's surname, taken from the list
              in <title>Pollard and Redgrave</title></valDesc></egXML>
        </p>
        <p
        >Constraints expressed in this way are purely documentary; to enforce them, the
            <gi>constraintSpec</gi> element described in section <ptr
            target="#TDTAGCONS"
          /> must be used. For
          example, to specify that an imaginary attribute <att
            scheme="imaginary"
          >ageAtDeath</att> must take
          positive integer values less than 150, the datatype <ident
            type="datatype"
          >teidata.numeric</ident>
          might be used in combination with a <gi
          >constraintSpec</gi> such as the following:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-ua"
          >
            <attDef ident="ageAtDeath">
              <desc>age in years at death</desc>
              <datatype><dataRef key="teidata.count" /></datatype>
              <constraintSpec ident="lessThan150" scheme="schematron">
                <constraint>
                  <sch:rule context="@ageAtDeath">
                    <sch:assert
                      test=". le 150"
                    >Age at death must be an integer less than 150.</sch:assert>
                  </sch:rule>
                </constraint>
              </constraintSpec>
            </attDef>
          </egXML>
        </p>
        <p>The elements <gi>altIdent</gi>, <gi>equiv</gi>, <gi
          >gloss</gi> and <gi>desc</gi> may all be used in
          the same way as they are elsewhere to describe fully the meaning of a coded value, as in the
          following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-do"
          >
            <valItem ident="dub">
              <altIdent xml:lang="fr">dou</altIdent>
              <equiv name="unknown" />
              <gloss>dubious</gloss>
              <desc
              >used when the application of this element is doubtful or uncertain</desc>
            </valItem>
          </egXML>
        </p>
        <p
        >Where all the possible values for an attribute can be enumerated, the datatype
            <ident
          >teidata.enumerated</ident> should be used, together with a <gi
          >valList</gi> element
          specifying the values and their significance, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-iy"
          ><valList type="closed">
              <valItem ident="req"><gloss>required</gloss></valItem>
              <valItem ident="rec"><gloss>recommended</gloss></valItem>
              <valItem ident="opt"><gloss>optional</gloss></valItem>
            </valList>
          </egXML>
           Note the use of the <gi
          >gloss</gi> element here to explain the otherwise less than obvious meaning
          of the codes used for these values. Since this value list specifies that it is of type
            <val
          >closed</val>, only the values enumerated are legal, and an ODD processor will typically
          enforce these constraints in the schema fragment generated.</p>
        <p>The <gi
          >valList</gi> element can also be used to provide illustrative examples of the kinds of
          values expected without listing all of them. In such cases the <att
          >type</att> attribute will have
          the value <val>open</val>, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-bx"
          ><attDef ident="type" usage="opt">
              <desc
                versionDate="2005-01-14"
                xml:lang="en"
              >characterizes the movement, for example as an
                entrance or exit.</desc>
              <desc
                versionDate="2007-12-20"
                xml:lang="ko"
              >예를 들어 입장 또는 퇴장과 같은, 이동의 특성을 기술한다.</desc>
              <datatype>
                <dataRef key="teidata.enumerated" />
              </datatype>
              <valList type="open">
                <valItem ident="entrance">
                  <desc
                    versionDate="2007-06-27"
                    xml:lang="en"
                  >character is entering the stage.</desc>
                  <desc
                    versionDate="2007-12-20"
                    xml:lang="ko"
                  >등장인물이 무대에 등장하고 있다.</desc>
                </valItem>
                <valItem ident="exit">
                  <desc
                    versionDate="2007-06-27"
                    xml:lang="en"
                  >character is exiting the stage.</desc>
                  <desc
                    versionDate="2007-12-20"
                    xml:lang="ko"
                  >등장인물이 무대에서 퇴장하고 있다.</desc>
                </valItem>
                <valItem ident="onStage">
                  <desc
                    versionDate="2007-07-04"
                    xml:lang="en"
                  >character moves on stage</desc>
                  <desc
                    versionDate="2007-12-20"
                    xml:lang="ko"
                  >등장인물이 무대에서 이동한다.</desc>
                </valItem>
              </valList>
            </attDef></egXML>
           The datatype will be <ident
            type="datatype"
          >teidata.enumerated</ident> in either case.</p>
        <p>The <gi>valList</gi> or <gi
          >dataRef</gi> elements may also be used (as a child of the
            <gi
          >content</gi> element) to put constraints on the permitted content of an element, as noted at
            <ptr
            target="#TDTAGCONT"
          />. This use is not however supported by all schema languages, and is
          therefore not recommended if support for non-RELAX NG systems is a consideration.</p>
      </div>
      <!-- removed this section since it adds little to the existing examples, and we are likely to change list/@type values in the near future. removed discussion of alternated attributes also since it would be better done in pure ODD -->
      <!-- div type="div4" xml:id="TDATTex"><head>Examples</head>
<p>The following <gi>attList</gi> demonstrates some of the
possibilities; for more detailed examples, consult the tagged version of
the reference material in these Guidelines.

<egXML xmlns="http://www.tei-c.org/ns/Examples"><attList>
    <attDef ident="type">
      <desc>describes the form of the list.</desc>
      <datatype><rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/></datatype>
      <defaultVal>simple</defaultVal>
      <valList type="semi">
        <valItem ident="ordered">
          <desc>list items are numbered or lettered. </desc>
        </valItem>
        <valItem ident="bulleted">
          <desc>list items are marked with a bullet or other 
                 typographic device. </desc>
        </valItem>
        <valItem ident="simple">
          <desc>list items are not numbered or bulleted.</desc>
        </valItem>
        <valItem ident="gloss">
          <desc>each list item glosses some term or
            concept, which is given by a label element preceding
           the list item.</desc>
        </valItem>
      </valList>
      <remarks>
        <p>The formal syntax of the element declarations allows
        <gi>label</gi> tags to be omitted from lists tagged <tag>list
        type="gloss"</tag>; this is however a semantic error.</p>
      </remarks>
    </attDef>
  </attList> </egXML>
 </p>
<p>In the following example, the <att>org</att> attribute is used to
indicate that instances of the element concerned may bear either a
<att scheme="imaginary">bar</att> attribute or a <att
scheme="imaginary">baz</att> attribute, but not both. The <att
scheme="imaginary">bax</att> attribute is always available: <egXML xml:lang="und"
xmlns="http://www.tei-c.org/ns/Examples"><attList>
<attDef ident="bax">
  <datatype>
    <rng:text/>
  </datatype>
 
</attDef>
<attList org="choice">
<attDef ident="bar">
  <datatype>
    <rng:text/>
  </datatype>

</attDef>
<attDef ident="baz">
  <datatype>
    <rng:text/>
  </datatype>
  
</attDef>
</attList>  
</attList>
</egXML>
</p>
</div-->
    </div>
    <div xml:id="TDPM">
      <head>Processing Models</head>
      <p
      >As far as possible, the TEI defines elements and their attributes in a way which is entirely
        independent of their subsequent processing, since its intention is to maximize the reusability of
        encoded documents and their use in multiple contexts. Nevertheless, it can be very useful to specify
        one or more possible models for such processing, both to clarify the intentions of the encoder, and to
        provide default behaviours for a software engineer to implement when documents conforming to a
        particular TEI customization are processed. To that end, the following elements may be used to
        document one or more <term
        >processing models</term> for a given element. <specList>
          <specDesc key="model" />
          <specDesc key="modelGrp" />
          <specDesc key="modelSequence" />
        </specList>
      </p>
      <p
      >One or more of these elements may appear directly within an element specification to define the
        processing anticipated for that element, more specifically how it should be processed to produce the
        kind of output indicated by the <att
        >output</att> attribute. Where multiple such elements appear
        directly within an <gi
        >elementSpec</gi>, they are understood to document mutually exclusive processing
        models, possibly for different outputs or applicable in different contexts. Alternatively, the
          <gi>modelGrp</gi> element may be used to group alternative <gi
        >model</gi> elements intended for a
        single kind of output. The <gi
        >modelSequence</gi> element is provided for the case where a sequence of
        models is to be processed, functioning as a single unit.</p>
      <p
      >A processing model suggests how a given element may be transformed to produce one or more outputs.
        The model is expressed in terms of <term>behaviours</term> and <term
        >parameters</term>, using
        high-level formatting concepts familiar to software engineers and web designers, such as
          <soCalled>block</soCalled> or <soCalled
        >inline</soCalled>. As such, it has a different purpose from
        existing TEI mechanisms for documenting the appearance of source materials, such as the global
        attributes <att>rend</att>, <att>rendition</att> and <att
        >style</att>, described in sections <ptr target="#HD57-1" /> and <ptr
          target="#COHQW"
        />. It does not necessarily describe anything present in
        the original source, nor does it necessarily represent its original structure or semantics. A
        processing model is a template description, which may be used to simplify the task of producing or
        customizing the stylesheets needed by a formatting engine or any other form of processor.</p>
      <div type="div3" xml:id="TDPMPM">
        <head>The TEI processing model</head>
        <p>The <gi
          >model</gi> element is used to document the processing model intended for a particular
          element in an abstract manner, independently of its implementation in whatever processing language
          is chosen. This is achieved by means of the following attributes and elements: <specList
          >
            <specDesc
              key="model"
              atts="predicate behaviour output useSourceRendition cssClass"
            />
            <specDesc key="outputRendition" atts="scope" />
          </specList> The mandatory <att
          >behaviour</att> attribute defines in broad terms how an element
          should be processed, for example as a block or as an inline element. The optional
            <att
          >predicate</att> attribute may be used to specify a subset of contexts in which this model
          should be applicable: for example, an element might be treated as a block element in some contexts,
          but not in others. The <att
          >output</att> attribute supplies a name for the output for which this
          model is intended, for example for screen display, for a printed reading copy, for a scholarly
          publication, etc. The way in which an element should be rendered is declared independently of its
          behaviour, using either the attribute <att
          >useSourceRendition</att> or the element
            <gi>outputRendition</gi>. These Guidelines recommend that <gi
          >outputRendition</gi> be expressed
          using the W3C Cascading Stylesheet Language (CSS), but other possibilities are not excluded. The
          particular language used may be documented by means of the <gi
          >styleDefDecl</gi> element described
          in <ptr target="#HD57-1a" />. <!-- version? reference ? -->
        </p>
      </div>
      <div type="div3" xml:id="TDPMOR">
        <head>Output Rendition </head>
        <p
        >Here is a simple example of a processing model which might be included in the specification for an
          element such as <gi>hi</gi> or <gi
          >foreign</gi>. The intent is that these elements should be
          presented inline using an italic font.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-xq"
          >
            <model behaviour="inline">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
           If the <gi>rendition</gi> element, or the attributes <att
          >style</att>, <att>rend</att>, or
            <att
          >rendition</att> have already been used in the source document to indicate elements that were
          originally rendered in italic, and we wish simply to follow this in our processing, then there is no
          need to include an <gi
          >outputRendition</gi> element, and the attribute <att
          >useSourceRendition</att>
          could be used as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-su"
            source="#UND"
          >
            <model behaviour="inline" useSourceRendition="true" />
          </egXML>
           Any rendition information present in the source document will be ignored unless the
            <att>useSourceRendition</att> attribute has the value <val
          >true</val>. If that is the case, then
          such information will be combined with any rendition information supplied by the
            <gi
          >outputRendition</gi> element. For example, using CSS, an element which appears in the source
          as follows
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-zu"
          >
            <hi style="font-weight:bold;">this is in bold</hi>
          </egXML>
           would appear in bold and italic if processed by the following model
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-tr"
          >
            <model behaviour="inline" useSourceRendition="true">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
        </p>
      </div>
      <div type="div3" xml:id="TDPMCC">
        <head>CSS Class</head>
        <p
        >In a typical workflow processing TEI documents for display on the web, a system designer will often
          wish to use an externally defined CSS stylesheet. The <att
          >cssClass</att> attribute simplifies the
          task of maintaining compatibility amongst the possibly many applications using such a stylesheet and
          also enables a TEI application to specify the names of classes to be used for particular processing
          models. For example, supposing that the associated CSS stylesheet includes a CSS class called
            <ident
          >labeled-list</ident>, the following processing model might be used to request it be used
          for <gi>list</gi> elements containing a child <gi>label</gi> element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-pr"
            source="#UND"
          >
            <elementSpec ident="list" mode="change">
              <model predicate="label" behaviour="list" cssClass="labeled-list">
                <!-- ... -->
              </model>
            </elementSpec>
          </egXML>
        </p>
        <p
        >In the following example, a table will be formatted using renditional information provided in the
          source if that is available, or by an external stylesheet, using one of the CSS classes specified,
          if it is not:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-zu"
            source="#UND"
          >
            <elementSpec mode="change" ident="table">
              <!-- Preserve original rendition for tables which contain @rendition hints -->
              <model
                predicate=".//row/@rendition or .//cell/@rendition"
                behaviour="table"
                useSourceRendition="true"
              />
              <!-- Use bootstrap for default table styling -->
              <model
                behaviour="table"
                useSourceRendition="true"
                cssClass="table table-hover table-bordered"
              />
            </elementSpec>
          </egXML>
        </p>
        <p
        >As discussed further below, the input data available to a processing model is by default the
          content of the element being processed, together with its child nodes.</p>
        <!--  <p> From a workflow point of view, a web designer would usually prepare external CSS to
          style HTML output. To provide means to specify persistent class names that can be reused
          across models and for both static and dynamic content in a consistent way, a
            <att>cssClass</att> attribute is available on a <gi>model</gi>. Value passed via
            <att>cssClass</att> should contain a name, or multiple names, of CSS classes to be
          passed through to the output. It is understood that definitions for these class names will
          be provided in an external stylesheet.-->
        <!-- Just imagine you have to tell your designer to adjust all his neatly organised stuff to the arbitrary, non-telling class names produced by the PM.
          to specify persistent and human/designer-friendly class names to be passed through to the output
          the intention that designer can specify necessary styling in static css
          Also, in a real-world app you'll have a mix of static and dynamic content, and you want to reuse your classes for both in a consistent way.
           -->
        <!-- Here is an example of a processing model for table elements using <att>cssClass</att>. The
          intent is that if there are informations on source formatting preserved in
            <att>rendition</att> attributes on table rows or cells, these should be applied, but
          otherwise classes from Bootstrap framework should be used to provide pretty formatting for
          tables. <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec mode="change" ident="table">
              <!-\- Preserve original rendition for tables which contain @rendition hints -\->
              <model predicate=".//row/@rendition or .//cell/@rendition" behaviour="table"
                useSourceRendition="true"/>
              <!-\- Use bootstrap for default table styling -\->
              <model behaviour="table" useSourceRendition="true"
                cssClass="table table-hover table-bordered"/>
            </elementSpec>
          </egXML>
        </p>-->
      </div>
      <div type="div3" xml:id="TDPMMC">
        <head>Model Contexts and Outputs</head>
        <p
        >Sometimes different processing models are required for the same element in different contexts. For
          example, we may wish to process the <gi
          >quote</gi> element as an inline italic element when it
          appears inside a <gi
          >p</gi> element, but as an indented block when it appears elsewhere. To achieve
          this, we need to change the specification for the <gi
          >quote</gi> element to include two
            <gi>model</gi> elements as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-aq"
          >
            <elementSpec ident="quote" mode="change"><model
                predicate="ancestor::p"
                behaviour="inline"
              >
                <outputRendition>font-style: italic;</outputRendition>
              </model>
              <model behaviour="block">
                <outputRendition>left-margin: 2em;</outputRendition>
              </model></elementSpec>
          </egXML>
           As noted above, these two models are mutually exclusive. The first processing model will be used
          only for <gi
          >quote</gi> elements which match the XPath expression given as value for the
            <att
          >predicate</att> attribute. All other element occurrences will use the second processing
          model.</p>
        <p
        >When, as here, multiple behaviours are required for the same element, it will often be the case
          that the appropriate processing will depend on the context. It may however be the case that the
          choice of an appropriate model will be made on the basis of the intended output. For example, we
          might wish to define quite different behaviours when a document is to be displayed on a mobile
          device and when it is to be displayed on a desktop screen. Different behaviours again might be
          specified for a print version intended for the general reader, and for a print version aimed at the
          technical specialist.</p>
        <p>The <gi
          >modelGrp</gi> element can be used to group together all the processing models which have in
          common a particular intended output, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-cj"
          >
            <modelGrp output="mobile">
              <model behaviour="inline" predicate="@rend='inline'">
                <outputRendition>font-size: 7pt;</outputRendition>
              </model>
              <model behaviour="block" predicate="@rend='block'">
                <outputRendition>text-color: red;</outputRendition>
              </model>
            </modelGrp>
            <modelGrp output="print">
              <model behaviour="inline" predicate="@rend='inline'">
                <outputRendition>font-size: 12pt;</outputRendition>
              </model>
              <model
                behaviour="block"
                useSourceRendition="true"
                predicate="@rend='block'"
              >
                <outputRendition>text-align: center;</outputRendition>
              </model>
            </modelGrp>
          </egXML>
        </p>
      </div>
      <div type="div3" xml:id="TDPMMB">
        <head>Behaviours and their parameters</head>
        <p
        >In the examples above we have used without explanation or definition two simple
            <term>behaviours</term>: <ident>inline</ident> and <ident
          >block</ident>, but many other behaviours
          are possible. A list of recommended behaviour names forms part of the specification for the element
            <gi
          >model</gi>. A processing model can specify any named behaviour, some of which have additional
            <term>parameters</term>. The <ident>parameters</ident> of a <ident
          >behaviour</ident> resemble the
          arguments of a function in many programming languages: they provide names which can be used to
          distinguish particular parts of the input data available to the process used to implement the
          behaviour in question.</p>
        <p
        >The following elements are used to represent and to define parameters: <specList
          >
            <specDesc key="param" atts="name" />
            <specDesc key="paramList" />
            <specDesc key="paramSpec" />
          </specList></p>
        <p
        >By default, a processor implementing the TEI processing model for a particular element has
          available to it as input data the content of the element itself, and all of its children. One or
          more <gi>param</gi> elements may be supplied within a <gi
          >model</gi> element to specify
            <term
          >parameters</term> which modify this, either by selecting particular parts of the default
          input data, or by selecting data which would not otherwise be available. In either case, the value
          supplied for the parameter is given as an XPath expression, evaluated with respect to the element
          node being processed. An arbitrary name (defined in the corresponding <gi
          >paramSpec</gi>) is also
          supplied to a processor to identify each parameter.</p>
        <p>For example, an element such as the TEI <gi
          >ref</gi> element will probably be associated with a
          processing model which treats it as a hyperlink. But a hyperlink (in most implementations) often has
          two associated pieces of information: the address indicated, and some textual content serving to
          label the link . In HTML, the former is provided as value of the <att
            scheme="HTML"
          >href</att>
          element, and the latter by the content of an <gi
            scheme="HTML"
          >a</gi> element. In the following
          processing model we define a behaviour called <ident
          >link</ident>, which will use whatever is
          indicated by the parameter called <ident>uri</ident>
          <!--, and the latter by a parameter
          called <ident>content</ident>, both of which are -->
          to provide the former, while the latter is provided by the content of the <gi
          >ref</gi> element itself:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-uz"
            source="#UND"
          >
            <elementSpec ident="ref" mode="add">
              <model behaviour="link">
                <param name="uri" value="@target" />
                <param name="content" value="." />
              </model>
            </elementSpec></egXML>
           The <att>value</att> attribute of a <gi
          >param</gi> element supplies an XPath expression that
          indicates where the required value may be found. The context for this XPath is the element which is
          being processed; hence in this example, the <ident
          >uri</ident> parameter takes the value of the
            <att>target</att> attribute on the <gi
          >ref</gi> element being processed. The <ident>content</ident>
          parameter indicates that the content of that <gi
          >ref</gi> element should be provided as its value. (This parameter is not
          strictly necessary, since by default the whole content of the element being processed is always available to a processor, but
          supplying it in this way makes the procedure more explicit).
       </p>
        <p
        >All the parameters available for a given behaviour are defined as a part of the definition of the
          behaviour itself, as further discussed in section <ptr
            target="#TDPMDEF"
          /> below.</p>
        <p>As a further example, the TEI <gi
          >choice</gi> element requires a different behaviour for which the
          name <ident>alternate</ident> is proposed as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-kh"
            source="#UND"
          >
            <elementSpec ident="choice" mode="change">
              <model predicate="sic and corr" behaviour="alternate">
                <param name="default" value="corr" />
                <param name="alternate" value="sic" />
              </model></elementSpec>
          </egXML>
         The processing model shown here will be selected for processing a <gi
          >choice</gi> element which has both <gi>sic</gi> and <gi
          >corr</gi> child elements.
          The names <ident>default</ident> and <ident
          >alternate</ident> here are provided for convenience.
          The  <ident
          >default</ident> parameter provides the value of the child <gi
          >corr</gi> element, and the <ident>alternate</ident> 
            parameter will provide that of the child <gi
          >sic</gi> elements. If neither <gi
          >param</gi> element was supplied, both elements would
            still be available to an application, but the application would need to distinguish them for itself.
        </p>
        <p>A <gi
          >choice</gi> element might contain multiple corrections, each with differing values for their
            <att
          >cert</att> attribute. In the following processing model, we will accept as value of the <ident
          >default</ident> attribute only
            those child <gi>corr</gi> elements which have a value <val
          >high</val> for that attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-db"
            source="#UND"
          >
            <elementSpec ident="choice" mode="change">
              <model predicate="sic and corr" behaviour="alternate">
                <param name="default" value="corr[@cert='high']" />
                <param name="alternate" value="sic" />
              </model></elementSpec>
          </egXML>
        </p>
        <p>A <gi
          >choice</gi> element might contain several different pairs of alternate elements (<gi
          >abbr</gi>
          and <gi>expan</gi>, <gi>orig</gi> and <gi
          >reg</gi>, etc.) We might wish to group together a set of
          processing models for these, for example to determine which of the possible alternatives is
          displayed by default whenever a <gi
          >choice</gi> element is processed for output to the web:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-it"
            source="#UND"
          >
            <elementSpec ident="choice" mode="change">
              <modelGrp output="web">
                <model predicate="sic and corr" behaviour="alternate">
                  <param name="default" value="corr[@cert='high']" />
                  <param name="alternate" value="sic" />
                </model>
                <model predicate="abbr and expan" behaviour="alternate">
                  <param name="default" value="expan[1]" />
                  <param name="alternate" value="abbr" />
                </model>
                <model predicate="orig and reg" behaviour="alternate">
                  <param name="default" value="reg" />
                  <param name="alternate" value="orig" />
                </model></modelGrp>
            </elementSpec>
          </egXML>
        </p>
        <p
        >If nothing matches the XPath defining the value of a particular parameter (e.g. if in the above
          example there is no correction with <att>cert</att>=<val
          >high</val>) then the <ident>default</ident>
          parameter has no value. It is left to implementors to determine how null-valued parameters should be
          processed.</p>
      </div>
      <div type="div3" xml:id="TDPMOU">
        <head>Outputs</head>
        <p>As noted above, the <att
          >output</att> attribute is used to associate particular processing models
          with a specific type of output. The following example documents a range of processing intentions for
          the <gi
          >date</gi> element, intended to cope with at least the following three situations:</p>
        <list rend="numbered">
          <item
          >there is text inside the element, and the output is print; </item>
          <item>there is no text inside the element but there is a <att
            >when</att> attribute, and the output
            is print; </item>
          <item>there is a <att
            >when</att> attribute, there is text inside the element, and the output is
            web</item>
        </list>
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDPMOU-egXML-pf"
          source="#UND"
        >
          <elementSpec ident="date" mode="change">
            <modelGrp output="print">
              <model predicate="text()" behaviour="inline" />
              <model predicate="@when and not(text())" behaviour="inline">
                <param name="content" value="@when" />
              </model>
            </modelGrp>
            <model output="web" predicate="@when" behaviour="alternate">
              <param name="default" value="." />
              <param name="alternate" value="@when" />
            </model>
          </elementSpec>
        </egXML>
        <p
        >For output to print we supply two processing models, one for the simplest case where the content of
          the <gi
          >date</gi> is to be treated as an inline element, and the other for the case where there is
          no content and the value of the <att
          >when</att> attribute is to be used in its place. This is
          specified by a parameter, called <ident
          >content</ident> in this example. For output to web, we use
          the <ident
          >alternate</ident> behaviour discussed in the previous section to indicate that by default
          the content of the element will be used, while retaining access to the value of the <att
          >when</att>
          attribute, this time via a parameter called <ident
          >alternate</ident>.</p>
      </div>
      <div xml:id="TDPMMS">
        <head>Model sequence</head>
        <p
        > As well as being combined to form model groups, several models may be combined to form a
            <term
          >model sequence</term>. All of the individual components of a model sequence are understood
          to be applied, rather than considered to be mutually exclusive alternatives. For example, we might
          wish to define two different behaviours for a <gi
          >note</gi> element: the inline behaviour should be
          used to display the value of the note number (given by its <att
          >n</att> attribute), while a
          different behaviour (here called <ident
          >footnote</ident>) should be used to display the content of
          the element at a specified place, given by the parameter <ident
          >place</ident>. Because both of these
          actions are required, the two models are grouped by a <gi
          >modelSequence</gi> element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMS-egXML-ym"
            source="#UND"
          >
            <elementSpec ident="note" mode="change">
              <modelSequence output="print">
                <model behaviour="inline">
                  <param name="content" value="@n" />
                </model>
                <model behaviour="footnote">
                  <param name="place" value="'foot'" />
                </model>
              </modelSequence>
            </elementSpec>
          </egXML>
        </p>
        <p>The value of the parameter called <ident
          >place</ident> above is an XPath expression supplying an
          arbitrary string (<q
          >foot</q>), which is therefore quoted. It is left to implementors to validate or
          constrain the possible values for such expressions.</p>
      </div>
      <!-- another example would be nice -->
      <div xml:id="TDPMDEF">
        <head>Defining a processing model</head>
        <p
        >The processing model for an element is defined using some combination of <gi
          >model</gi>,
            <gi>modelSequence</gi>, or <gi>modelGrp</gi> elements within the <gi
          >elementSpec</gi> element containing its specification.
          The processing to be carried out is defined by means of the behaviour specified for each
            <gi
          >model</gi> element, possibly supplying specified values for a number of named parameters. The
          parameters available for a given behaviour are specified using a number of <gi
          >param</gi> elements
          grouped together in a <gi>paramList</gi> element. This <gi
          >paramList</gi> is supplied within the
            <gi
          >valItem</gi> used to document and name the behaviour. Here for example is the <gi
          >valItem</gi>
          which defines the <ident>link</ident> behaviour presented above:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-jc"
          >
            <valItem ident="link">
              <desc>create a hyperlink</desc>
              <paramList>
                <paramSpec ident="content">
                  <desc
                  >supplies the location of some content describing the link</desc>
                </paramSpec>
                <paramSpec ident="uri">
                  <desc>supplies the location of the intended hyperlink</desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>Similarly the <gi
          >valItem</gi> which defines the behaviour named <ident
          >alternate</ident> includes specifications for two
          parameters: one also called <ident
          >alternate</ident> and the other called <ident>default</ident>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-uc"
          >
            <valItem ident="alternate">
              <desc
                versionDate="2015-08-21"
                xml:lang="en"
              >support display of alternative visualisations, for
                example by displaying the preferred content, by displaying both in parallel, or by toggling
                between the two.</desc>
              <paramList>
                <paramSpec ident="default">
                  <desc
                    versionDate="2015-08-21"
                    xml:lang="en"
                  >supplies the location of the preferred
                    content</desc>
                </paramSpec>
                <paramSpec ident="alternate">
                  <desc
                    versionDate="2015-08-21"
                    xml:lang="en"
                  >supplies the location of the alternative
                    content</desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>The suggested behaviours provided by the <gi
          >model</gi> element are informally defined using
          commonly understood terminology, but specific details of how they should be implemented are left to
          the implementor. Such decisions may vary greatly depending on the kind of processing environment,
          the kind of output envisaged, etc. The intention is to reduce as far as possible any requirement for
          the implementor to be aware of TEI-specific rules, and to maximize the ability of the ODD to express
          processing intentions without fully specifying an implementation.</p>
      </div>
      <div type="div3" xml:id="TDPMIP">
        <head>Implementation of Processing Models</head>
        <p
        >As elsewhere in these Guidelines, the recommendations of this section are intended to be
          implementation-agnostic, not favouring any particular implementation method or technology. An
          implementor may choose, for example, whether to pre-process processing model specifications into a
          free standing <soCalled
          >pipeline</soCalled>, or to extract and process them dynamically during
          document processing. However, although implementors are generally free to interpret the processing
          model documentation according to their own requirements, some general assumptions underlie the
          recommendations made here: <list>
            <item>If a <gi>model</gi> element has no child <gi
              >param</gi> elements, the action specified by
              its behaviour should be applied to the whole element node concerned, including its child nodes
              of whatever type. If that behaviour requires distinguishing particular parts of the input, an
              implementation may choose either to make those distinctions itself, or to raise an error.</item>
            <item>If a <gi>model</gi> element has no <att
              >predicate</att> or <att>output</att> attribute then
              it is assumed to apply to all instances of the element defined in its parent
                <gi
              >elementSpec</gi> for all outputs. Otherwise its applicability depends on these
              attributes.</item>
            <item>Only one of the <gi
              >model</gi>s is to be applied for a particular instance of the element, except when they appear
              within a <gi>modelSequence</gi>
            </item>
            <item>A <soCalled
              >matching</soCalled> model is one where the element to be processed satisfies the XPath in the 
              <att>predicate</att> attribute of the <gi>model</gi> or <gi
              >modelSequence</gi> and the current 
              output method matches the method specified in the <att
              >output</att> attribute of the <gi>model</gi>, 
              <gi>modelSequence</gi>, or a containing <gi>modelGrp</gi>. A <gi
              >model</gi> or <gi>modelSequence</gi> 
              without a <att
              >predicate</att> always matches the element to be processed. A <gi
              >model</gi>, 
              <gi>modelGrp</gi>, or <gi>modelSequence</gi> without an <att
              >output</att> attribute matches any output method.</item>
            <item
            >Processing Model implementations must execute only the first matching <gi
              >model</gi> or 
              <gi>modelSequence</gi> in document order.</item>
            <item>If there are two or more <gi
              >model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att
              >output</att> attributes then the implementation should choose the
                <gi>model</gi> appropriate to the desired output. </item>
            <item>If there are two or more <gi
              >model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att
              >predicate</att> attributes then the implementation should choose the
                <gi>model</gi> whose <att
              >predicate</att> provides the most specific context (where
                <term
              >specific</term> is understood in the same way as in XSLT) <!-- need reference -->
            </item>
          </list> In the following example, which shows part of the element specification for the <gi
          >head</gi>
          element, there are two <gi
          >model</gi> elements, one with and one without a <att>predicate</att>
          attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMIP-egXML-yn"
          >
            <model behaviour="inline" predicate="parent::list">
              <desc
                versionDate="2015-03-02"
                xml:lang="en"
              >Model for list headings</desc>
              <!-- ... -->
            </model>
            <model behaviour="heading">
              <desc
                versionDate="2016-03-02"
                xml:lang="en"
              >Default model for all headings.</desc>
              <!-- ... -->
            </model>
          </egXML>
          In this example, an implementation should use the first processing model only for <gi
          >head</gi>
          elements with a <gi>list</gi> element as parent; for all other <gi
          >head</gi> elements, the second
          processing model should be used.</p>
        <!--<p> Where the models are only distinguished by the <att>output</att> attribute, then the
          taret form of output should determine which <gi>model</gi> element is applicable. In the
          case of truly ambiguous rules, the implemntation is left to decide how to process these.
          To be clear, two <gi>model</gi> elements inside an <gi>elementSpec</gi> for the
            <gi>head</gi> element with no distinguishing <att>output</att> or <att>predicate</att>
          attributes are not necessarily an error, though an implementation may decide to treat it
          as such.</p>
        <p>This lightly specified implementation model should be interpreted as broadly similar to
          the processing model for XSLT.</p>
-->
        <!-- deleted the foregoing since it repeats points already made-->
        <specGrp xml:id="TDSG6" n="Elements for documenting processing models">
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/model.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelSequence.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelGrp.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/outputRendition.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramList.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramSpec.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/param.xml"
          />
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/att.predicate.xml"
          />
        </specGrp>
      </div>
    </div>
  </div>
  <div type="div3" xml:id="TDCLA">
    <head>Class Specifications</head>
    <p>The element <gi>classSpec</gi> is used to document either an <term
      >attribute class</term> or a
        <soCalled>model class</soCalled>, as defined in section <ptr
        target="#STEC"
      />. A corresponding
        <gi
      >classRef</gi> element may be used to select a specific named class from those available. <specList
      >
        <specDesc key="classSpec" atts="type " />
        <specDesc key="classRef" atts="expand" />
        <specDesc key="attList" atts="org" />
      </specList>
    </p>
    <p
    >A model class specification does not list all of its members. Instead, its members declare that they
      belong to it by means of a <gi
      >classes</gi> element contained within the relevant <gi>elementSpec</gi>.
      This will contain a <gi
      >memberOf</gi> element for each class of which the relevant element is a member,
      supplying the name of the relevant class. For example, the <gi
      >elementSpec</gi> for the element
        <gi>hi</gi> contains the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cb"
        xml:lang="und"
        source="#UND"
      ><classes>
          <memberOf key="model.hiLike" />
        </classes>
      </egXML>
       This indicates that the <gi
      >hi</gi> element is a member of the class with identifier <ident
        type="class"
      >model.hiLike</ident>. The <gi
      >classSpec</gi> element that documents this class contains
      the following declarations:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-sy"
      ><classSpec type="model" ident="model.hiLike">
          <desc
          >groups phrase-level elements related to highlighting that have no specific semantics </desc>
          <classes>
            <memberOf key="model.highlighted" />
          </classes>
        </classSpec>
      </egXML>
       which indicate that the class <ident
        type="class"
      >model.hiLike</ident> is actually a member (or
      subclass) of the class <ident type="class">model.highlighted</ident>.</p>
    <p
    >The function of a model class declaration is to provide another way of referring to a group of
      elements. It does not confer any other properties on the elements which constitute its membership.</p>
    <p>The attribute <att>type</att> is used to distinguish between <soCalled
      >model</soCalled> and
        <soCalled
      >attribute</soCalled> classes. In the case of attribute classes, the attributes provided by
      membership in the class are documented by an <gi
      >attList</gi> element contained within the
        <gi
      >classSpec</gi>. In the case of model classes, no further information is needed to define the class
      beyond its description, its identifier, and optionally any classes of which it is a member.</p>
    <p
    >When a model class is referenced in the content model of an element (i.e. by means of a
        <gi>classRef</gi> element within the <gi>content</gi> of an <gi
      >elementSpec</gi>), its meaning will
      depend on the value of its <att>expand</att> attribute.</p>
    <p>If this attribute is not specified, the <gi
      >classRef</gi> is interpreted to mean an alternated list of
      all the current members of the class named. For example, suppose that the members of the class <ident
        type="class"
      >model.hiLike</ident> are elements <gi>hi</gi>, <gi
        scheme="imaginary"
      >it</gi>, and <gi scheme="imaginary">bo</gi>. Then a content model such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cr"
        xml:lang="und"
        source="#UND"
      ><content>
          <classRef key="model.hiLike" />
        </content></egXML>
      would be equivalent to the explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-bz"
        xml:lang="und"
        source="#UND"
      ><content>
        <alternate>
          <elementRef key="hi" />
          <elementRef key="it" />
          <elementRef key="bo" />
        </alternate>
      </content></egXML>
      (or, to use RELAX NG compact syntax,
      <code>( hi | it | bo )</code>).
      However, a content model of <code
      ><![CDATA[<classRef
      expand="sequence"/>]]></code> would be equivalent to the
      following explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-zi"
        xml:lang="und"
        source="#UND"
      ><content>
        <sequence>
          <elementRef key="hi" />
          <elementRef key="it" />
          <elementRef key="bo" />
      </sequence></content></egXML>
      (or, in RELAX NG compact syntax,
    <code>( hi, it, bo )</code>).</p>
    <!-- <p>The following suffixes, appended with an underscore, can be given to a class name when it is referenced in a
        content model: <list type="gloss">
          <label>alternation</label>
          <item>members of the class are alternatives</item>
          <label>sequence</label>
          <item>members of the class are to be provided in sequence</item>
          <label>sequenceOptional</label>
          <item>members of the class may be provided, in sequence, but are optional</item>
          <label>sequenceOptionalRepeatable</label>
          <item>members of the class may be provided one or more times, in sequence, but are optional</item>
          <label>sequenceRepeatable</label>
          <item>members of the class must be provided one or more times, in sequence</item>
        </list>
      </p>
      <p>Thus a reference to <ident type="class">model.hiLike_sequenceOptional</ident> in a content model would be
        equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:optional>
              <rng:ref name="hi"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="it"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="bo"/>
            </rng:optional>
          </rng:zeroOrMore></egXML> A reference to <ident type="class">model.hiLike_sequenceRepeatable</ident> would
        however be equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:oneOrMore>
              <rng:ref name="hi"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="it"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="bo"/>
            </rng:oneOrMore>
          </rng:zeroOrMore></egXML> and a reference to <ident type="class"
          >model.hiLike_sequenceOptionalRepeatable</ident> would be equivalent to: <egXML xml:lang="und"
          xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:zeroOrMore>
              <rng:ref name="hi"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="it"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="bo"/>
            </rng:zeroOrMore>
          </rng:zeroOrMore></egXML></p>
      <p>The <soCalled>sequence</soCalled> in which members of a class appear in a content model when one of the
        sequence options is used is that in which the elements are declared.</p>
      <p>In principle, all these possibilities are available to any element making reference to any class. The
          <gi>classSpec</gi> element defining the class may however limit the possibilities by means of its
          <att>generate</att> attribute, which can be used to say that this particular model may only be referenced in a
        content model with the suffixes it specifies. For example, if the <gi>classSpec</gi> for <ident type="class"
          >model.hiLike</ident> took the form <tag>classSpec ident="model.hiLike" generate="sequence
          sequenceOptional"</tag> then a content model referring to (say) <ident type="class"
          >model.hiLike_sequenceRepeatable</ident> would be regarded as invalid by an ODD processor.</p>-->
    <p>An attribute class (a <gi>classSpec</gi> of <att>type</att>
      <val>atts</val>) contains an <gi
      >attList</gi> element which lists the attributes that all the members of
      that class inherit from it. For example, the class <ident
        type="class"
      >att.interpLike</ident> defines a
      small set of attributes common to all elements which are members of that class: those attributes are
      listed by the <gi>attList</gi> element contained by the <gi
      >classSpec</gi> for <ident
        type="class"
      >att.interpLike</ident>. When processing the documentation elements for elements which are members of
      that class, an ODD processor is required to extend the <gi
      >attList</gi> (or equivalent) for such
      elements to include any attributes defined by the <gi
      >classSpec</gi> elements concerned. There is a
      single global attribute class, <ident
        type="class"
      >att.global</ident>, to which some modules contribute
      additional attributes when they are included in a schema.</p>
    <specGrp xml:id="TDSG5" n="Element specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/content.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/att.repeatable.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/model.contentPart.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/sequence.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/alternate.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/interleave.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintDecl.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraint.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintSpec.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attList.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attDef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/datatype.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataRef.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataFacet.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/defaultVal.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valDesc.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valItem.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valList.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/textNode.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/anyElement.xml"
      />
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/empty.xml"
      />
    </specGrp>
  </div>
  <div type="div3" xml:id="TDENT">
    <head>Macro Specifications</head>
    <p>The <gi
      >macroSpec</gi> element is used to declare and document predefined strings or patterns not
      otherwise documented by the elements described in this section. A corresponding <gi
      >macroRef</gi>
      element may be used to select a specific named pattern from those available. Patterns are used as a
      shorthand chiefly to describe common content models and datatypes, but may be used for any purpose. The
      following elements are used to represent patterns: <specList>
        <specDesc key="macroSpec" />
        <specDesc key="macroRef" atts="key" />
      </specList>
    </p>
  </div>
  <div xml:id="TDB1">
    <head>Building a TEI Schema</head>
    <!-- this lot doesnt belong here -->
    <p
    >The specification elements, and some of their children, are all members of the <ident
        type="class"
      >att.identified</ident> class, from which they inherit the following attributes: <specList
      >
        <specDesc key="att.identified" atts="ident predeclare module" />
      </specList> This attribute class is a subclass of the <ident
        type="class"
      >att.combinable</ident> class
      from which it (and some other elements) inherits the following attribute: <specList
      >
        <specDesc key="att.combinable" atts="mode" />
      </specList> This attribute class, in turn, is a subclass of the <ident
        type="class"
      >att.deprecated</ident> class, from which it inherits the following attribute: <specList
      >
        <specDesc key="att.deprecated" atts="validUntil" />
      </specList> The <att
      >validUntil</att> attribute may be used to signal an intent to remove a construct
      from future versions of the schema being specified.</p>
    <xi:include href="../../Specs/att.combinable.xml" />
    <xi:include href="../../Specs/att.identified.xml" />
    <xi:include href="../../Specs/att.deprecated.xml" />
    <p>The <gi>elementSpec</gi>, <gi>attDef</gi> and <gi
      >schemaSpec</gi> specification elements also have an
      attribute which determines which namespace to which the object being created will belong. In the case of
        <gi
      >schemaSpec</gi>, this namespace is inherited by all the elements created in the schema, unless
      they have their own <att>ns</att>. <specList>
        <specDesc key="att.namespaceable" />
      </specList>
    </p>
    <xi:include href="../../Specs/att.namespaceable.xml" />
    <p
    >These attributes are used by an ODD processor to determine how declarations are to be combined to form
      a schema or DTD, as further discussed in this section.</p>
    <!-- end of this lot -->
    <div xml:id="TDbuild">
      <head>TEI customizations</head>
      <p>As noted above, a TEI schema is defined by a <gi
        >schemaSpec</gi> element containing an arbitrary
        mixture of explicit declarations for objects (i.e. elements, classes, patterns, or macro
        specifications) and references to other objects containing such declarations (i.e. references to
        specification groups, or to modules). A major purpose of this mechanism is to simplify the process of
        defining user customizations, by providing a formal method for the user to combine new declarations
        with existing ones, or to modify particular parts of existing declarations.</p>
      <p
      >In the simplest case, a user-defined schema might just combine all the declarations from two
        nominated modules:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-kf"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="core" />
            <moduleRef key="linking" />
          </schemaSpec></egXML>
         An ODD processor, given such a document, should combine the declarations which belong to the named
        modules, and deliver the result as a schema of the requested type. It may also generate documentation
        for the elements declared by those modules. No source is specified for the modules, and the schema
        will therefore combine the declarations found in the most recent release version of the TEI Guidelines
        known to the ODD processor in use.</p>
      <p>The value specified for the <att
        >source</att> attribute, when it is supplied as a URL, specifies any
        convenient location from which the relevant ODD files may be obtained. For the current release of the
        TEI Guidelines, a URL in the form
          <code
        >http://www.tei-c.org/Vault/P5/x.y.z/xml/tei/odd/p5subset.xml</code> may be used, where
          <code>x.y.z</code> represents the P5 version number, e.g. <code
        >1.3.0</code>. Alternatively, if the
        ODD files are locally installed, it may be more convenient to supply a value such as
          <val>../ODDs/p5subset.xml"</val>.
        <!--Returning to the above example, 
<egXML xml:lang="und"
       xmlns="http://www.tei-c.org/ns/Examples"><schemaSpec
                                                    ident="example" source="http://www.tei-c.org/release/xml/tei/odd/Source/Guidelines/fr/guidelines-en.xml">
<moduleRef key="core"/>
<moduleRef key="linking"/>
</schemaSpec></egXML>
would have a similar effect, except that the French language source for the
most recent version of the Guidelines would be used instead.--></p>
      <p>The value for the <att
        >source</att> attribute may be any form of URI. A set of TEI-conformant
        specifications in a form directly usable by an ODD processor must be available at the location
        indicated. When no <att
        >source</att> value is supplied, an ODD processor may either raise an error or
        assume that the location of the current release of the TEI Guidelines is intended.</p>
      <p
      >If the source is specified in the form of a private URI, the form recommended is
          <code>aaa:x.y.z</code>, where <code
        >aaa</code> is a prefix indicating the markup language in use,
        and <code>x.y.z</code> indicates the version number. For example, <code
        >tei:1.2.1</code> should be
        used to reference release 1.2.1 of the current TEI Guidelines. When such a URI is used, it will
        usually be necessary to translate it before such a file can be used in blind interchange.</p>
      <p>The effect of a <gi
        >moduleRef</gi> element is to include in the schema all declarations provided by
        that module. This may be modified by means of the attributes <att
        >include</att> and <att>except</att>
        which allow the encoder to supply an explicit lists of elements from the stated module which are to be
        included or excluded respectively. For example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-zo"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="core" except="add del orig reg" />
            <moduleRef key="linking" include="linkGrp link" />
          </schemaSpec></egXML>
         The schema specified here will include all the elements supplied by the core module except for
          <gi>add</gi>, <gi>del</gi>, <gi>orig</gi>, and <gi
        >reg</gi>. It will also include only the
          <gi>linkGrp</gi> and <gi
        >link</gi> elements from the linking module. </p>
      <p>Alternatively, the element <gi
        >elementRef</gi> may be used to indicate explicitly which elements are
        to be included in a schema. The same effect as the preceding example might thus be achieved by the
        following:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ww"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="core" except="add del orig reg" />
            <elementRef key="linkGrp" />
            <elementRef key="link" />
          </schemaSpec></egXML>
         Note that in this last case, there is no need to specify the name of the module from which the two
        element declarations are to be found; in the TEI scheme, element names are unique across all modules.
        The module is simply a convenient way of grouping together a number of related declarations.</p>
      <p
      >In the same way, a schema may select a subset of the attributes available in a specific class, 
      using the <gi>classRef</gi> element to point to an attribute class:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-oq"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
          <moduleRef key="tei" />
          <!-- ... -->
          <classRef key="att.global.linking" include="corresp" />
          <!-- ... -->
        </schemaSpec></egXML>
        Here, only the <att
        >corresp</att> attribute is included; the other attributes in the class
        are not available. The same effect can be achieved using <att
        >except</att>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-om"
          xml:lang="en"
          source="#UND"
        ><schemaSpec ident="example">
          <moduleRef key="tei" />
          <!-- ... -->
          <classRef
              key="att.global.linking"
              except="copyOf exclude next prev sameAs select synch"
            />
          <!-- ... -->
        </schemaSpec></egXML>
      </p>
      <p
      >A schema may also include declarations for new elements, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ys"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="header" />
            <moduleRef key="verse" />
            <elementSpec ident="soundClip">
              <classes><memberOf key="model.pPart.data" /></classes>
            </elementSpec>
          </schemaSpec></egXML>
         A declaration for the element <gi
          scheme="imaginary"
        >soundClip</gi>, which is not defined in the TEI
        scheme, will be added to the output schema. This element will also be added to the existing TEI class
          <ident
          type="class"
        >model.pPart.data</ident>, and will thus be available in TEI conformant
        documents. Attributes from existing TEI classes could be added to the new element using <gi
        >attRef</gi>:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-de"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
          <moduleRef key="header" />
          <moduleRef key="verse" />
          <elementSpec ident="soundClip">
            <classes><memberOf key="model.pPart.data" /></classes>
            <attList>
              <attRef class="att.global.source" key="source" />
            </attList>
          </elementSpec>
        </schemaSpec></egXML>
        This will provide the <att>source</att> attribute from the <ident
          type="class"
        >att.global.source</ident> class on the new 
        <gi scheme="imaginary">soundClip</gi> element.
      </p>
      <p
      >A schema might also include re-declarations of existing elements, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-wi"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="example">
            <moduleRef key="header" />
            <moduleRef key="teistructure" />
            <elementSpec ident="head" mode="change">
              <content><macroRef key="macro.xtext" /></content>
            </elementSpec>
          </schemaSpec>
        </egXML>
         The effect of this is to redefine the content model for the element <gi
        >head</gi> as plain text, by
        over-riding the <gi>content</gi> child of the selected <gi
        >elementSpec</gi>. The attribute
        specification <code
        >mode="change"</code> has the effect of over-riding only those children elements of
        the <gi
        >elementSpec</gi> which appear both in the original specification and in the new specification
        supplied above: <gi
        >content</gi> in this example. Note that if the value for <att
        >mode</att> were
          <val
        >replace</val>, the effect would be to replace all children elements of the original
        specification with the children elements of the new specification, and thus (in this example) to
        delete all of them except <gi>content</gi>.</p>
      <p
      >A schema may not contain more than two declarations for any given component. The value of the
          <att
        >mode</att> attribute is used to determine exactly how the second declaration (and its
        constituents) should be combined with the first. The following table summarizes how a processor should
        resolve duplicate declarations; the term <term
        >identifiable</term> refers to those elements which can
        have a <att>mode</att> attribute: <table xml:id="TDbuild-table-ue">
          <row role="label">
            <cell>mode value</cell>
            <cell>existing declaration</cell>
            <cell>effect</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>no</cell>
            <cell
            >add new declaration to schema; process its children in add mode</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>yes</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>yes</cell>
            <cell
            >retain existing declaration; process new children in replace mode; ignore existing
              children</cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>yes</cell>
            <cell
            >process identifiable children according to their modes; process unidentifiable children in
              replace mode; retain existing children where no replacement or change is provided </cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>yes</cell>
            <cell>ignore existing declaration and its children</cell>
          </row>
        </table>
      </p>
    </div>
    <div type="div3" xml:id="ST-aliens">
      <head>Combining TEI and Non-TEI Modules</head>
      <p
      >In the simplest case, all that is needed to include a non-TEI module in a schema is to reference its
        RELAX NG source using the <att>url</att> attribute on <gi
        >moduleRef</gi>. The following specification,
        for example, creates a schema in which declarations from the non-TEI module <ident
          type="file"
        >svg11.rng</ident> (defining Standard Vector Graphics) are included. To avoid any risk of name
        clashes, the schema specifies that all TEI patterns generated should be prefixed by the string "TEI_".
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-oe"
          xml:lang="und"
          source="#UND"
        >
          <schemaSpec prefix="TEI_" ident="testsvg" start="TEI svg">
            <moduleRef key="header" />
            <moduleRef key="core" />
            <moduleRef key="tei" />
            <moduleRef key="textstructure" />
            <moduleRef url="svg11.rng" />
          </schemaSpec></egXML>
      </p>
      <p
      >This specification generates a single schema which might be used to validate either a TEI document
        (with the root element <gi
        >TEI</gi>), or an SVG document (with a root element <gi
        >svg:svg</gi>), but
        would <emph>not</emph> validate a TEI document containing <gi
        >svg:svg</gi> or other elements from the
        SVG language. For that to be possible, the <gi
        >svg:svg</gi> element must become a member of a TEI
        model class (<ptr
          target="#STEC"
        />), so that it may be referenced by other TEI elements. To achieve
        this, we modify the last <gi
        >moduleRef</gi> in the above example as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-bm"
          xml:lang="und"
          source="#UND"
        >
          <moduleRef url="svg11.rng">
            <content>
              <rng:define name="TEI_model.graphicLike" combine="choice">
                <rng:ref name="svg" />
              </rng:define>
            </content>
          </moduleRef>
        </egXML>
      </p>
      <p>This states that when the declarations from the <ident
          type="file"
        >svg11.rng</ident> module are
        combined with those from the other modules, the declaration for the model class <ident
          type="class"
        >model.graphicLike</ident> in the TEI module should be extended to include the element
          <gi
        >svg:svg</gi> as an alternative. This has the effect that elements in the TEI scheme which define
        their content model in terms of that element class (notably <gi
        >figure</gi>) can now include it. A
        RELAX NG schema generated from such a specification can be used to validate documents in which the TEI
          <gi
        >figure</gi> element contains any valid SVG representation of a graphic, embedded within an
          <gi>svg:svg</gi> element.</p>
      <!-- add something on @base attribute ? -->
    </div>
    <div type="div2" xml:id="TD-LinkingSchemas">
      <head>Linking Schemas to XML Documents</head>
      <p>Schemas can be linked to XML documents by means of the <tag
          type="pi"
        >?xml-model?</tag> processing
        instruction described in the W3C Working Group Note <title
          level="m"
        >Associating Schemas with XML
          documents</title> (<ptr
          target="https://www.w3.org/TR/xml-model/"
        />). <tag
          type="pi"
        >?xml-model?</tag> can be used for any type of schema, and may be used for multiple schemas: <eg
          xml:space="preserve"
        ><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
<?xml-model href="checkLinks.sch" type="application/xml" schematypens="http://purl.oclc.org/dsdl/schematron" ?>
<?xml-model href="tei_tite.odd" type="application/tei+xml" schematypens="http://www.tei-c.org/ns/1.0" ?>]]></eg>
        This example includes a standard RELAX NG schema, a Schematron schema which might be used for checking
        that all pointing attributes point at existing targets, and also a link to the TEI ODD file from which
        the RELAX NG schema was generated. See also <ptr
          target="#HDSCHSPEC"
        /> for details of another method
        of linking an ODD specification into your file by including a <gi
        >schemaSpec</gi> element in
          <gi>encodingDesc</gi>.</p>
    </div>
  </div>
  <div type="div2" xml:id="TDformal">
    <head>Module for Documentation Elements</head>
    <p
    >The module described in this chapter makes available the following components:
    <moduleSpec xml:id="DTDDTD" ident="tagdocs">
        <idno type="FPI">Documentation Elements</idno>
        <desc
          xml:lang="en"
          versionDate="2019-07-07"
        >Documentation of TEI and other XML markup languages</desc>
        <desc
          xml:lang="fr"
          versionDate="2018-07-12"
        >Éléments de déclaration d’un modèle</desc>
        <desc xml:lang="zh-TW" versionDate="2018-07-12">TEI模組說明</desc>
        <desc
          xml:lang="it"
          versionDate="2018-07-12"
        >Documentazione dei moduli TEI</desc>
        <desc
          xml:lang="pt"
          versionDate="2018-07-12"
        >Documentação dos módulos TEI</desc>
        <desc xml:lang="ja" versionDate="2018-07-12">タグ定義モジュール</desc>
    </moduleSpec>
    The selection and combination of modules to form a TEI schema is
    described in <ptr target="#STIN" />.</p> <p>The elements described
    in this chapter are all members of one of three classes: <ident
        type="class"
      >model.oddDecl</ident>, <ident
        type="class"
      >model.oddRef</ident>, or <ident
        type="class"
      >model.phrase.xml</ident>, with the exceptions of
    <gi>schemaSpec</gi> (a member of <ident
        type="class"
      >model.divPart</ident>) and both <gi>eg</gi> and <gi>egXML</gi>
    (members of <ident type="class">model.common</ident> and <ident
        type="class"
      >model.egLike</ident>). All of these classes are
    declared along with the other general TEI classes, in the basic
    structure module documented in <ptr target="#ST" />.</p>
    <p>In addition, some elements are members of the <ident
        type="class"
      >att.identified</ident> class, which is documented in
    <ptr target="#TDbuild" /> above.</p>
    <specGrp>
      <specGrpRef target="#TDSG1" />
      <specGrpRef target="#TDSG2" />
      <specGrpRef target="#TDSG3" />
      <specGrpRef target="#TDSG4" />
      <specGrpRef target="#TDSG5" />
    </specGrp>
  </div>
</div>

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
@@ -1150,10 +1150,9 @@
         space for
         the content of the
         <gi>egXML</gi>
         element. For example:
-        <eg
-          xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
+        <eg xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
 to mark any technical term, thus:
 <egXML xmlns="http://www.tei-c.org/ns/Examples">
   This <term>recursion</term> is 
   giving me a headache.</egXML></p>]]></eg>
@@ -1164,17 +1163,15 @@
         , either by using
         entity references to represent the opening angle bracket, or by wrapping the whole example
         in a CDATA
         marked section:
-        <eg
-          xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
+        <eg xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
 to mark any technical term, thus:
 <egXML xmlns="http://www.tei-c.org/ns/Examples">
   This &lt;term&gt;recursion&lt;/term&gt; is 
   giving me a headache.</egXML></p>]]></eg>
         or, equivalently:
-        <eg
-          xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
+        <eg xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
 to mark any technical term, thus:
 <egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
   This <term>recursion</term> is 
   giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
@@ -4787,10 +4784,9 @@
         <ptr target="https://www.w3.org/TR/xml-model/"/>
         ).
         <tag type="pi">?xml-model?</tag>
         can be used for any type of schema, and may be used for multiple schemas:
-        <eg
-          xml:space="preserve"><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
+        <eg xml:space="preserve"><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
 <?xml-model href="checkLinks.sch" type="application/xml" schematypens="http://purl.oclc.org/dsdl/schematron" ?>
 <?xml-model href="tei_tite.odd" type="application/tei+xml" schematypens="http://www.tei-c.org/ns/1.0" ?>]]></eg>
         This example includes a standard RELAX NG schema, a Schematron schema which might be used
         for checking

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:rng="http://relaxng.org/ns/structure/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xmlns:xi="http://www.w3.org/2001/XInclude"
  xml:id="TD"
  n="27"
  type="div1">
  <head>Documentation Elements</head>
  <p>
    This chapter describes a module which may be used for the documentation of the XML elements and
    element
    classes which make up any markup scheme, in particular that described by the TEI Guidelines, and
    also for
    the automatic generation of schemas or DTDs conforming to that documentation. It should be used
    also by
    those wishing to customize or modify these Guidelines in a conformant manner, as further
    described in
    chapters
    <ptr target="#MD"/>
    and
    <ptr target="#CF"/>
    and may also be useful in the documentation of any
    other comparable encoding scheme, even though it contains some aspects which are specific to the
    TEI and
    may not be generally applicable.
  </p>
  <p>
    An overview of the kind of processing environment envisaged for the module described by this
    chapter may
    be helpful. In the remainder of this chapter we refer to software which provides such a
    processing
    environment as an
    <term>ODD processor</term>
    .
    <note place="bottom">
      ODD is short for
      <q>
        One Document Does it
        all
      </q>
      , and was the name invented by the original TEI Editors for the predecessor of the system
      currently used for this purpose. See further
      <ptr target="#Burnard1995b"/>
      and
      <ptr target="#TD-BIBL-01"/>
      .
    </note>
    Like any other piece of XML software, an ODD processor may be instantiated in many ways: the
    current system uses a number of XSLT stylesheets which are freely available from the TEI, but
    this
    specification makes no particular assumptions about the tools which will be used to provide an
    ODD
    processing environment.
  </p>
  <p>
    As the name suggests, an ODD processor uses a single XML document to generate multiple
    outputs. These
    outputs will include:
    <list rend="bulleted">
      <item>
        formal reference documentation for elements, attributes, element
        classes, patterns, etc. such as
        those provided in
        <ptr target="#REF-ELEMENTS"/>
        below;
      </item>
      <item>
        detailed descriptive documentation, embedding some parts of the formal reference
        documentation,
        such as the tag description lists provided in this and other chapters of these Guidelines;
      </item>
      <item>
        declarative code for one or more XML schema languages, such as RELAX NG, W3C Schema, ISO
        Schematron, or DTD.
      </item>
      <!-- item>declarative code for fragments which can be assembled to make up
an XML Document Type Declaration.</item-->
    </list>
  </p>
  <p>
    The input required to generate these outputs consists of running prose, and special purpose
    elements
    documenting the components (elements, classes, etc.) which are to be declared in the chosen
    schema
    language. All of this input is encoded in XML using elements defined in this chapter. In order
    to support
    more than one schema language, these elements constitute a comparatively high-level model which
    can then
    be mapped by an ODD processor to the specific constructs appropriate for the schema language in
    use.
    Although some modern schema languages such as RELAX NG or W3C Schema natively support
    self-documentary
    features of this kind, we have chosen to retain the ODD model, if only for reasons of
    compatibility with
    earlier versions of these Guidelines. For reasons of backwards compatibility, the ISO standard
    XML schema
    language RELAX NG (
    <ptr target="http://www.relaxng.org"/>
    ) may be used as a means of declaring content
    models and datatypes, but it is also possible to express content models using native TEI XML
    constructs.
    We also use the ISO Schematron language to define additional constraints beyond those expressed
    in the
    content model, as further discussed in
    <ptr target="#TDTAGCONS"/>
    below.
  </p>
  <p>
    In the TEI system, a
    <term>schema</term>
    is built by combining element and attribute declarations, more
    or less as required. Each element is documented by an appropriate
    <term>specification element</term>
    and
    has an identifier unique across the whole TEI scheme. For convenience, these specifications are
    grouped
    into a number of discrete
    <term>modules</term>
    , which can also be combined more or less as required. Each
    major chapter of these Guidelines defines a distinct module. Each module declares a number of
    <term>elements</term>
    specific to that module, and may also populate particular
    <term>classes</term>
    .
    All classes are available globally, irrespective of the module in which they are
    declared; particular
    modules extend the meaning of a class by adding elements or attributes to it. Wherever
    possible, element
    content models are defined in terms of classes rather than in terms of specific
    elements. Modules can also
    declare particular
    <term>patterns</term>
    , which act as short-cuts for commonly used content models or
    class references.
  </p>
  <p>
    In the present chapter, we discuss the components needed to support this system. In
    addition, section
    <ptr target="#TDphrase"/>
    discusses some general purpose elements which may be useful in any kind of
    technical documentation, wherever there is need to talk about technical features of an XML
    encoding such
    as element names and attributes. Section
    <ptr target="#TDmodules"/>
    discusses the elements which are used
    to document XML
    <term>modules</term>
    and their high-level components. Section
    <ptr target="#TDcrystals"/>
    discusses the elements which document XML elements and their attributes, element classes, and
    generic
    patterns or macros. Finally, section
    <ptr target="#TDformal"/>
    provides a summary overview of the elements
    provided by this module.
  </p>
  <div
    xml:id="TDphrase"
    type="div2">
    <head>Phrase Level Documentary Elements</head>
    <div
      xml:id="TDphraseTE"
      type="div3">
      <head>Phrase Level Terms</head>
      <p>
        In any kind of technical documentation, the following phrase-level elements may be found
        useful for
        marking up strings of text which need to be distinguished from the running text because they
        come from
        some formal language:
        <specList>
          <specDesc
            atts="lang"
            key="code"/>
          <specDesc key="ident"/>
        </specList>
        Like other phrase-level elements used to indicate the semantics of a typographically
        distinct string, these are members of the
        <ident type="class">model.emphLike</ident>
        class. They are
        available anywhere that running prose is permitted when the module defined by this chapter
        is included
        in a schema.
      </p>
      <p>
        The
        <gi>code</gi>
        and
        <gi>ident</gi>
        elements are intended for use when citing brief passages in some
        formal language such as a programming language, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-mq"
          source="#UND">
          <p>
            If the variable
            <ident>z</ident>
            has a value of zero, a statement such as
            <code>x=y/z</code>
            will
            usually cause a fatal error.
          </p>
        </egXML>
      </p>
      <p>
        If the cited phrase is a mathematical or chemical formula, the more specific
        <gi>formula</gi>
        element
        defined by the
        <ident type="module">figures</ident>
        module (
        <ptr target="#FTFOR"/>
        ) may be more
        appropriate.
      </p>
      <p>
        A further group of similar phrase-level elements is also defined for the special case of
        representing
        parts of an XML document:
        <specList>
          <specDesc key="att"/>
          <specDesc key="gi"/>
          <specDesc key="tag"/>
          <specDesc key="val"/>
        </specList>
        These elements constitute the
        <ident type="class">model.phrase.xml</ident>
        class, which is
        also a subclass of
        <ident type="class">model.phrase</ident>
        . They are also available anywhere that
        running prose is permitted when the module defined by this chapter is included in a schema.
      </p>
      <p>
        As an example of the recommended use of these elements, we quote from an imaginary TEI
        working paper:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-ak"
          source="#NONE">
          <p>
            The
            <gi>gi</gi>
            element is used to tag element
            names when they appear in the text; the
            <gi>tag</gi>
            element however is used to show how a tag as
            such might appear. So one might talk of an occurrence of the
            <gi>blort</gi>
            element which had been
            tagged
            <tag>blort type='runcible'</tag>
            . The
            <att>type</att>
            attribute may take any name token as
            value; the default value is
            <val>spqr</val>
            , in memory of its creator.
          </p>
        </egXML>
      </p>
      <p>
        Within technical documentation, it is also often necessary to provide more extended examples
        of usage
        or to present passages of markup for discussion. The following special elements are provided
        for these
        purposes:
        <specList>
          <specDesc key="eg"/>
          <specDesc key="egXML"/>
        </specList>
      </p>
      <p>
        Like the
        <gi>code</gi>
        element, the
        <gi>egXML</gi>
        element is used to mark strings of formal code, or
        passages of XML markup. The
        <gi>eg</gi>
        element may be used to enclose any kind of example, which will
        typically be rendered as a distinct block, possibly using particular formatting
        conventions, when the
        document is processed. It is a specialized form of the more general
        <gi>q</gi>
        element provided by the
        TEI core module. In documents containing examples of XML markup, the
        <gi>egXML</gi>
        element should be
        used for preference, as further discussed below in
        <ptr target="#TDeg"/>
        , since the content of this
        element can be checked for well-formedness.
      </p>
      <p>
        These elements are added to the class
        <ident type="class">model.egLike</ident>
        when this module is
        included in a schema. That class is a part of the general
        <ident type="class">model.inter</ident>
        class, thus permitting
        <gi>eg</gi>
        or
        <gi>egXML</gi>
        elements to appear either within or between
        paragraph-like elements.
      </p>
    </div>
    <div
      xml:id="TDphraseEA"
      type="div3">
      <head>Element and Attribute Descriptions</head>
      <p>
        Within the body of a document using this module, the following elements may be used to
        reference
        parts of the specification elements discussed in section
        <ptr target="#TDcrystals"/>
        , in particular
        the brief prose descriptions these provide for elements and attributes.
        <specList>
          <specDesc key="specList"/>
          <specDesc
            atts="atts"
            key="specDesc"/>
        </specList>
      </p>
      <p>
        TEI practice recommends that a
        <gi>specList</gi>
        listing the elements under discussion introduce each
        subsection of a module's documentation. The source for the present section, for
        example, begins as
        follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseEA-egXML-jl"
          source="#SELF">
          <div>
            <head>Element and Attribute Descriptions</head>
            <p>
              Within the body of a document using this module, the following elements may be used to
              reference parts of the specification elements
discussed in section
              <ptr target="#TDcrystals"/>
              , in particular the brief prose descriptions these provide for elements and
              attributes.
              <specList>
                <specDesc key="specList"/>
                <specDesc
                  atts="atts"
                  key="specDesc"/>
              </specList>
            </p>
            <p>
              TEI practice recommends that a
              <gi>specList</gi>
              listing the elements under …
            </p>
            <!-- ... -->
          </div>
        </egXML>
      </p>
      <p>
        When formatting the
        <gi>ptr</gi>
        element in this example, an ODD processor might simply generate the
        section number and title of the section referred to, perhaps additionally inserting a link
        to the
        section. In a similar way, when processing the
        <gi>specDesc</gi>
        elements, an ODD processor may
        recover relevant details of the elements being specified (
        <gi>specList</gi>
        and
        <gi>specDesc</gi>
        in
        this case) from their associated declaration elements: typically, the details recovered will
        include a
        brief description of the element and its attributes. These, and other data, will be stored
        in a
        specification element elsewhere within the current document, or they may be supplied by the
        ODD
        processor in some other way, for example from a database. For this reason, the link to the
        required
        specification element is always made using a TEI-defined key rather than an XML IDREF
        value. The ODD
        processor uses this key as a means of accessing the specification element required. There is
        no
        requirement that this be performed using the XML ID/IDREF mechanism, but there is an
        assumption that
        the identifier be unique.
      </p>
      <p>
        A
        <gi>specDesc</gi>
        generates in the documentation the identifier, and also the contents of the
        <gi>desc</gi>
        child of whatever specification element is indicated by its
        <att>key</att>
        attribute,
        as in the example above. Documentation for any attributes specified by the
        <att>atts</att>
        attribute
        will also be generated as an associated attribute list.
      </p>
      <specGrp
        xml:id="TDSG1"
        n="Phrase-level elements for tag documentation">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/att.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/code.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/eg.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/egXML.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/gi.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/ident.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/tag.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/val.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specList.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specDesc.xml"/>
      </specGrp>
    </div>
  </div>
  <div
    xml:id="TDmodules"
    type="div2">
    <head>Modules and Schemas</head>
    <p>
      As mentioned above, the primary purpose of this module is to facilitate the documentation and
      creation
      of an XML schema derived from the TEI Guidelines. The following elements are provided for this
      purpose:
      <specList>
        <specDesc key="schemaSpec"/>
        <specDesc key="moduleSpec"/>
        <specDesc
          atts="include except"
          key="moduleRef"/>
        <specDesc key="specGrp"/>
        <specDesc key="specGrpRef"/>
        <specDesc key="attRef"/>
        <specDesc key="elementRef"/>
      </specList>
      <!-- HIC DESUNT MULTA -->
      A
      <term>module</term>
      is a convenient way of grouping together element and
      other declarations, and of associating an externally-visible name with the resulting group. A
      <term>specification group</term>
      performs essentially the same function, but the resulting group is
      not accessible outside the scope of the ODD document in which it is defined, whereas a module
      can be
      accessed by name from any TEI schema specification. Elements, and their attributes, element
      classes, and
      patterns are all individually documented using further elements described in section
      <ptr target="#TDcrystals"/>
      below; part of that specification includes the name of the module to which the
      component belongs.
    </p>
    <p>
      An ODD processor generating XML DTD or schema fragments from a document marked up according to
      the
      recommendations of this chapter will generate such fragments for each
      <gi>moduleSpec</gi>
      element found.
      For example, the chapter documenting the TEI module for names and dates contains a module
      specification
      like the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-au"
        source="#SELF">
        <moduleSpec ident="namesdates">
          <idno type="FPI">Names and Dates</idno>
          <desc>Additional elements for names and dates</desc>
        </moduleSpec>
      </egXML>
      together with specifications for all the elements, classes, and patterns which make up that
      module,
      expressed using
      <gi>elementSpec</gi>
      ,
      <gi>classSpec</gi>
      , or
      <gi>macroSpec</gi>
      elements as appropriate.
      (These elements are discussed in section
      <ptr target="#TDcrystals"/>
      below.) Each of those
      specifications carries a
      <att>module</att>
      attribute, the value of which is
      <code>namesdates</code>
      . An
      ODD processor encountering the
      <gi>moduleSpec</gi>
      element above can thus generate a schema fragment for
      the TEI
      <ident type="module">namesdates</ident>
      module that includes declarations for all the elements
      (etc.) which reference it.
    </p>
    <p>
      In most realistic applications, it will be desirable to combine more than one module together
      to form a
      complete
      <term>schema</term>
      . A schema consists of references to one or more modules or specification
      groups, and may also contain explicit declarations or redeclarations of elements (see further
      <ptr target="#TDbuild"/>
      ). Any combination of modules can be used to create a schema
      <note place="bottom">
        The distinction between base and additional tagsets in earlier versions of the TEI scheme
        has not
        been carried forward into P5.
      </note>
    </p>
    <p>
      A schema can combine references to TEI modules with references to other (non-TEI) modules
      using
      different namespaces, for example to include mathematical markup expressed using MathML in a
      TEI
      document. By default, the effect of combining modules is to allow all of the components
      declared by the
      constituent modules to coexist (where this is syntactically possible: where it is not—for
      example,
      because of name clashes—a schema cannot be generated). It is also possible to over-ride
      declarations
      contained by a module, as further discussed in section
      <ptr target="#TDbuild"/>
    </p>
    <p>
      It is often convenient to describe and operate on sets of declarations smaller than the
      whole, and to
      document them in a specific order: such collections are called
      <term>specGrps</term>
      (specification
      groups). Individual
      <gi>specGrp</gi>
      elements are identified using the global
      <att>xml:id</att>
      attribute, and may then be referenced from any point in an ODD document using the
      <gi>specGrpRef</gi>
      element. This is useful if, for example, it is desired to describe particular groups of
      elements in a
      specific sequence. Note however that the order in which element declarations appear within the
      schema
      code generated from an ODD file element is not in general affected by the order of
      declarations within a
      <gi>specGrp</gi>
      .
    </p>
    <p>
      An ODD processor will generate a piece of schema code corresponding with the declarations
      contained by
      a
      <gi>specGrp</gi>
      element in the documentation being output, and a cross-reference to such a piece of
      schema code when processing a
      <gi>specGrpRef</gi>
      . For example, if the input text reads
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-yd"
        source="#NONE">
        <p>
          This module contains three red elements:
          <specGrp xml:id="RED">
            <elementSpec ident="beetroot">
              <!-- ... -->
            </elementSpec>
            <elementSpec ident="east">
              <!-- ... -->
            </elementSpec>
            <elementSpec ident="rose">
              <!-- ... -->
            </elementSpec>
          </specGrp>
          and two blue ones:
          <specGrp xml:id="BLUE">
            <elementSpec ident="sky">
              <!-- ... -->
            </elementSpec>
            <elementSpec ident="bayou">
              <!-- ... -->
            </elementSpec>
          </specGrp>
        </p>
      </egXML>
      then the output documentation will replace the two
      <gi>specGrp</gi>
      elements above with a
      representation of the schema code declaring the elements
      <gi scheme="imaginary">beetroot</gi>
      ,
      <gi scheme="imaginary">east</gi>
      , and
      <gi scheme="imaginary">rose</gi>
      and that declaring the elements
      <gi scheme="imaginary">sky</gi>
      and
      <gi scheme="imaginary">bayou</gi>
      respectively. Similarly, if the
      input text contains elsewhere a passage such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-oo"
        source="#NONE">
        <div>
          <head>An overview of the imaginary module</head>
          <p>
            The imaginary module contains declarations for coloured things:
            <specGrpRef target="#RED"/>
            <specGrpRef target="#BLUE"/>
          </p>
        </div>
      </egXML>
      then the
      <gi>specGrpRef</gi>
      elements may be replaced by an appropriate piece of reference text such as
      <q>The RED elements were declared in section 4.2 above</q>
      , or even by a copy of the relevant
      declarations. As stated above, the order of declarations within the imaginary module described
      above
      will not be affected in any way. Indeed, it is possible that the imaginary module will contain
      declarations not present in any specification group, or that the specification groups will
      refer to
      elements that come from different modules. Specification groups are always local to the
      document in
      which they are defined, and cannot be referenced externally (unlike modules).
    </p>
    <specGrp
      xml:id="TDSG2"
      n="Modules and Specification Groups">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/schemaSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrp.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrpRef.xml"/>
      <!--&stringVal;-->
    </specGrp>
  </div>
  <div
    xml:id="TDcrystals"
    type="div2">
    <head>Specification Elements</head>
    <p>
      The following elements are used to specify elements, classes, patterns, and datatypes:
      <specList>
        <specDesc key="elementSpec"/>
        <specDesc
          atts="generate"
          key="classSpec"/>
        <specDesc key="macroSpec"/>
        <specDesc key="dataSpec"/>
      </specList>
    </p>
    <p>
      Unlike most elements in the TEI scheme, each of these
      <soCalled>specification elements</soCalled>
      has a
      fairly rigid internal structure consisting of a large number of child elements which are
      always
      presented in the same
      order.
      Furthermore, since these elements all describe markup objects in broadly similar ways, they
      have several
      child elements in common. In the remainder of this chapter, we discuss first the elements
      which are
      common to all the specification elements, and then those which are specific to a particular
      type.
    </p>
    <p>
      Specification elements may appear at any point in an ODD document, both between and within
      paragraphs
      as well as inside a
      <gi>specGrp</gi>
      element, but the specification element for any particular component
      may only appear once (except in the case where a modification is being defined; see further
      <ptr target="#TDbuild"/>
      ). The order in which they appear will not affect the order in which they are
      presented within any schema module generated from the document. In documentation
      mode, however, an ODD
      processor will output the schema declarations corresponding with a specification element at
      the point in
      the text where they are encountered, provided that they are contained by a
      <gi>specGrp</gi>
      element,
      <!--. It will usually be convenient to group such declarations
together in some kind of logical sequence using the <gi>specGrp</gi>
element -->
      as discussed in the previous section. An ODD processor will also associate all declarations
      found with
      the nominated module, thus including them within the schema code generated for that
      module, and it will
      also generate a full reference description for the object concerned in a catalogue of markup
      objects.
      These latter two actions always occur irrespective of whether or not the declaration is
      included in a
      <gi>specGrp</gi>
      .
    </p>
    <specGrp
      xml:id="TDSG3"
      n="Specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroSpec.xml"/>
    </specGrp>
  </div>
  <div
    xml:id="TDcrystalsCE"
    type="div3">
    <head>Common Elements</head>
    <p>
      This section discusses the child elements common to all of the specification elements; some of
      these
      are defined in the core module (
      <ptr target="#COHTG"/>
      ). These child elements are used to specify the
      naming, description, exemplification, and classification of the specification elements.
    </p>
    <div
      xml:id="TDcrystalsCEdc"
      type="div4">
      <head>Description of Components</head>
      <p>
        <specList>
          <specDesc key="gloss"/>
          <specDesc key="desc"/>
          <specDesc
            atts="uri filter name predicate"
            key="equiv"/>
          <specDesc key="altIdent"/>
          <specDesc key="listRef"/>
          <specDesc key="remarks"/>
        </specList>
      </p>
      <p>
        The
        <gi>gloss</gi>
        element may be used to provide a brief explanation for the name of the object if
        this is not self-explanatory. For example, the specification for the element
        <gi>ab</gi>
        used to mark
        arbitrary blocks of text begins as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-gu">
          <elementSpec
            ident="ab"
            module="linking">
            <gloss>anonymous block</gloss>
            <!--... -->
          </elementSpec>
        </egXML>
        A
        <gi>gloss</gi>
        may also be supplied for an attribute name or an attribute value in similar
        circumstances:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-vf">
          <valList type="open">
            <valItem ident="susp">
              <gloss>suspension</gloss>
              <desc>
                the abbreviation provides the first letter(s) of the word or phrase, omitting the
                remainder.
              </desc>
            </valItem>
            <valItem ident="contr">
              <gloss>contraction</gloss>
              <desc>the abbreviation omits some letter(s) in the middle.</desc>
            </valItem>
            <!--...-->
          </valList>
        </egXML>
      </p>
      <p>
        Note that the
        <gi>gloss</gi>
        element is needed to explain the significance of the identifier for an
        item only when this is not apparent, for example because it is abbreviated, as in the above
        example.
        It should not be used to provide a full description of the intended meaning (this is the
        function of
        the
        <gi>desc</gi>
        element), nor to comment on equivalent values in other schemes (this is the purpose
        of the
        <gi>equiv</gi>
        element), nor to provide alternative versions of the
        <att>ident</att>
        attribute
        value in other languages (this is the purpose of the
        <gi>altIdent</gi>
        element).
      </p>
      <p>
        The contents of the
        <gi>desc</gi>
        element provide a brief characterization of the intended function
        of the object being documented in a form that permits its quotation out of context, as in
        the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ly">
          <elementSpec
            ident="foreign"
            module="core">
            <!--... -->
            <desc
              xml:lang="en"
              versionDate="2007-07-21">
              identifies a word or phrase as belonging to some
              language other than that of the surrounding text.
            </desc>
            <!--... -->
          </elementSpec>
        </egXML>
        By convention, a
        <gi>desc</gi>
        element begins with a verb such as
        <mentioned>contains</mentioned>
        ,
        <mentioned>indicates</mentioned>
        ,
        <mentioned>specifies</mentioned>
        , etc. and contains a single
        clause.
      </p>
      <p>
        Both the
        <gi>gloss</gi>
        and
        <gi>desc</gi>
        elements (in
        addition to
        <gi>exemplum</gi>
        ,
        <gi>remarks</gi>
        , and
        <gi>valDesc</gi>
        ) are members of
        <ident type="class">att.translatable</ident>
        , and thus carry the
        <att>versionDate</att>
        attributre. Where specifications are
        supplied in multiple languages, these elements may be repeated
        as often as needed. Each such element should carry both an
        <att>xml:lang</att>
        and a
        <att>versionDate</att>
        attribute to
        indicate the language used and the date on which the
        translated text was last checked against its source.
      </p>
      <xi:include href="../../Specs/att.translatable.xml"/>
      <p>
        The
        <gi>equiv</gi>
        element is used to document equivalencies between the concept represented by this
        object and the same concept as described in other schemes or ontologies. The
        <att>uri</att>
        attribute
        is used to supply a pointer to some location where such external concepts are defined. For
        example, to
        indicate that the TEI
        <gi>death</gi>
        element corresponds to the concept defined by the CIDOC CRM
        category E69, the declaration for the former might begin as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-jz"
          source="#UND">
          <elementSpec
            ident="death"
            module="namesdates">
            <equiv
              name="E69"
              uri="http://cidoc.ics.forth.gr/"/>
            <desc>
              <!--... -->
            </desc>
          </elementSpec>
        </egXML>
      </p>
      <p>
        The
        <gi>equiv</gi>
        element may also be used to map newly-defined elements onto existing constructs in
        the TEI, using the
        <att>filter</att>
        and
        <att>name</att>
        attributes to point to an implementation of
        the mapping. This is useful when a TEI customization (see
        <ptr target="#MD"/>
        ) defines
        <soCalled>shortcuts</soCalled>
        for convenience of data entry or markup readability. For example,
        suppose that in some TEI customization an element
        <gi scheme="imaginary">bo</gi>
        has been defined
        which is conceptually equivalent to the standard markup construct
        <tag>hi rend='bold'</tag>
        . The
        following declarations would additionally indicate that instances of the
        <gi scheme="imaginary">bo</gi>
        element can be converted to canonical TEI by obtaining a filter from the URI specified, and
        running the procedure with the name
        <ident>bold</ident>
        . The
        <att>mimeType</att>
        attribute specifies
        the language (in this case XSL) in which the filter is written:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-mf">
          <elementSpec
            ident="bo"
            ns="http://www.example.com/ns/nonTEI">
            <equiv
              filter="http://www.example.com/equiv-filter.xsl"
              mimeType="text/xsl"
              name="bold"/>
            <gloss>bold</gloss>
            <desc>contains a sequence of characters rendered in a bold face.</desc>
            <!-- ... -->
          </elementSpec>
        </egXML>
      </p>
      <p>
        The
        <gi>altIdent</gi>
        element is used to provide an alternative name for an object, for example using
        a different natural language. Thus, the following might be used to indicate that the
        <gi>abbr</gi>
        element should be identified using the German word
        <foreign>Abkürzung</foreign>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-aq"
          xml:lang="de">
          <elementSpec
            ident="abbr"
            mode="change">
            <altIdent xml:lang="de">Abkürzung</altIdent>
            <!--...-->
          </elementSpec>
        </egXML>
        In the same way, the following specification for the
        <gi>graphic</gi>
        element indicates that the
        attribute
        <att>url</att>
        may also be referred to using the alternate identifier
        <ident>href</ident>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ic"
          xml:lang="und">
          <elementSpec
            ident="graphic"
            mode="change">
            <attList>
              <attDef
                ident="url"
                mode="change">
                <altIdent>href</altIdent>
              </attDef>
              <!-- ... -->
            </attList>
          </elementSpec>
        </egXML>
      </p>
      <p>
        By default, the
        <gi>altIdent</gi>
        of a component is identical to the value of its
        <att>ident</att>
        attribute.
      </p>
      <p>
        The
        <gi>remarks</gi>
        element contains any additional commentary about how the item concerned may be
        used, details of implementation-related issues, suggestions for other ways of treating
        related
        information etc., as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-su">
          <elementSpec
            ident="foreign"
            module="core">
            <!--... -->
            <remarks>
              <p>
                This element is intended for use only where no other element is available to mark
                the phrase
                or words concerned. The global
                <att>xml:lang</att>
                attribute should be used in preference to
                this element where it is intended to mark the language of the whole of some text
                element.
              </p>
              <p>
                The
                <gi>distinct</gi>
                element may be used to identify phrases belonging to sublanguages or
                registers not generally regarded as true languages.
              </p>
            </remarks>
            <!--... -->
          </elementSpec>
        </egXML>
      </p>
      <p>
        A specification element will usually conclude with a list of references, each tagged using
        the
        standard
        <gi>ptr</gi>
        element, and grouped together into a
        <gi>listRef</gi>
        element: in the case of
        the
        <gi>foreign</gi>
        element discussed above, the list is as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-wm"
          xml:lang="und"
          source="#UND">
          <listRef>
            <ptr target="#COHQHF"/>
          </listRef>
        </egXML>
        where the value
        <val>COHQF</val>
        is the identifier of the section in these Guidelines where this
        element is fully documented.
      </p>
    </div>
    <div
      xml:id="TDeg"
      type="div4">
      <head>Exemplification of Components</head>
      <p>
        <specList>
          <specDesc key="exemplum"/>
          <specDesc key="eg"/>
          <specDesc
            atts="valid source"
            key="egXML"/>
        </specList>
      </p>
      <p>
        The
        <gi>exemplum</gi>
        element is used to combine a single illustrative example with an optional
        paragraph of commentary following or preceding it. The illustrative example itself may be
        marked up
        using either the
        <gi>eg</gi>
        or the
        <gi>egXML</gi>
        element.
      </p>
      <p>
        The
        <att>source</att>
        attribute may be used on either element to indicate the source from which an
        example is taken, typically by means of a pointer to an entry in an associated
        bibliography, as in the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDeg-egXML-bv"
          xml:lang="fr">
          &lt; exemplum versionDate="2008-04-06" xml:lang="fr" &gt; &lt; p &gt; L'element &lt; gi &gt; foreign &lt; /gi &gt; s'applique également
          aux termes considerés étrangers. &lt; /p &gt; &lt; egXML
          xmlns="http://www.tei-c.org/ns/Examples" source="#fr-ex-Queneau_Journ" &gt; &lt; p &gt; Pendant
          ce temps-là, dans le bureau du rez- de-chaussée, les secrétaires faisaient du &lt; foreign
          xml:lang="en" &gt; hulla-hoop &lt; /foreign &gt; . &lt; /p &gt; &lt; /egXML &gt; &lt; /exemplum &gt;
        </egXML>
      </p>
      <p>
        When, as here, an example contains valid XML markup, the
        <gi>egXML</gi>
        element should be used. In
        such a case, it will clearly be necessary to distinguish the markup within the example from
        the markup
        of the document itself. In an XML environment, this is easily done by using a different name
        space for
        the content of the
        <gi>egXML</gi>
        element. For example:
        <eg xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This <term>recursion</term> is 
  giving me a headache.</egXML></p>]]></eg>
      </p>
      <p>
        Alternatively, the XML tagging within an example may be
        <soCalled>escaped</soCalled>
        , either by using
        entity references to represent the opening angle bracket, or by wrapping the whole example
        in a CDATA
        marked section:
        <eg xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This &lt;term&gt;recursion&lt;/term&gt; is 
  giving me a headache.</egXML></p>]]></eg>
        or, equivalently:
        <eg xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
  This <term>recursion</term> is 
  giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
        However, escaping the markup in this way will make it impossible to validate, and should
        therefore
        generally be avoided.
      </p>
      <p>
        If the XML contained in an example is not well-formed then it must either be enclosed in a
        CDATA
        marked section, or
        <soCalled>escaped</soCalled>
        as above: this applies whether the
        <gi>eg</gi>
        or
        <gi>egXML</gi>
        is used. The
        <att>valid</att>
        attribute on
        <gi>egXML</gi>
        may be used to indicate the
        XML validity of the example with respect to some schema, as being valid, invalid, or
        feasibly valid.
      </p>
      <p>
        The
        <gi>egXML</gi>
        element should not be used to tag non-XML examples: the general purpose
        <gi>eg</gi>
        or
        <gi>q</gi>
        elements should be used for such purposes.
      </p>
    </div>
    <div
      xml:id="TDcrystalsCEcl"
      type="div4">
      <head>Classification of Components</head>
      <p>
        In the TEI scheme elements are assigned to one or more
        <term>classes</term>
        , which may themselves
        have subclasses. The following elements are used to indicate class membership:
        <specList>
          <specDesc key="classes"/>
          <specDesc
            atts="key"
            key="memberOf"/>
        </specList>
      </p>
      <p>
        The
        <gi>classes</gi>
        element appears within either the
        <gi>elementSpec</gi>
        or
        <gi>classSpec</gi>
        element. It specifies the classes of which the element or class concerned is a member by
        means of one
        or more
        <gi>memberOf</gi>
        child elements. Each such element references a class by means of its
        <att>key</att>
        attribute. Classes themselves are defined by the
        <gi>classSpec</gi>
        element described
        in section
        <ptr target="#TDCLA"/>
        below.
      </p>
      <p>
        For example, to show that the element
        <gi>gi</gi>
        is a member of the class
        <ident type="class">model.phrase.xml</ident>
        , the
        <gi>elementSpec</gi>
        which documents this element contains the
        following
        <gi>classes</gi>
        element:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEcl-egXML-tu"
          xml:lang="und"
          source="#UND">
          <classes>
            <memberOf key="model.phrase.xml"/>
          </classes>
        </egXML>
      </p>
      <specGrp
        xml:id="TDSG4"
        n="Common specification elements">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/remarks.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/listRef.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/exemplum.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/classes.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/memberOf.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/equiv.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/altIdent.xml"/>
      </specGrp>
    </div>
  </div>
  <div
    xml:id="TDTAG"
    type="div3">
    <head>Element Specifications</head>
    <p>
      The
      <gi>elementSpec</gi>
      element is used to document an element
    type, together with its associated attributes. In addition to the
    elements listed above, it may contain the following subcomponents:
      <specList>
        <specDesc
          atts="autoPrefix"
          key="content"/>
        <specDesc
          atts="scheme"
          key="constraintSpec"/>
        <specDesc
          atts="org"
          key="attList"/>
        <specDesc
          atts="behaviour"
          key="model"/>
      </specList>
    </p>
    <p>These subcomponents are discussed in the following sections.</p>
    <div xml:id="DEFCON">
      <head>Defining Content Models</head>
      <p>
        As described in
        <ptr target="#SG132"/>
        and
        <ptr target="#SG143"/>
        , the
        <term>content</term>
        of the element being
      defined — that is, what elements are allowed inside it, and in
      what order they are permitted — is described by its
        <term>content model</term>
        . The content model is defined by the
        <gi>content</gi>
        child of
        <gi>elementSpec</gi>
        . There are three
      distinctly different ways of specifying a content model:
        <list rend="bulleted">
          <item>
            The content model can be described using TEI elements
        defined by this chapter, as discussed in
            <ptr target="#DEFCONTEI"/>
            immediately below. Two such TEI elements
        that may be used to define a content model are
            <gi>dataRef</gi>
            and
            <gi>valList</gi>
            . But because these are
        most often used to define attribute values, they are discussed
        separately near the beginning and towards the end of
            <ptr target="#TDATTvs"/>
            , respectively.
          </item>
          <item>
            Alternatively, and primarily for backwards
        compatibility, the content model may be expressed using a
        RELAX NG pattern. This is discussed in
            <ptr target="#TDTAGCONT"/>
            , below.
          </item>
          <item>
            Lastly, content models may be expressed using a schema
        language other than TEI or RELAX NG, but no further
        recommendations on doing so are provided by these
        Guidelines.
          </item>
        </list>
      </p>
      <div xml:id="DEFCONTEI">
        <head>Defining Content Models: TEI</head>
        <p>
          In the simplest case, the content model of an element may
        be expressed using a single
          <gi>empty</gi>
          element as the only
        child of
          <gi>content</gi>
          . This describes the element being
        defined as
          <term>empty</term>
          , meaning a valid instance of
        said element can not have any content.
          <note place="bottom">
            It
        would still be allowed to contain comments or processing
        instructions, as these are not considered part of the content
        model.
          </note>
          <specList>
            <specDesc key="empty"/>
          </specList>
        </p>
        <p>
          More commonly, one or more of the following elements are used
      to define a content model:
          <specList>
            <specDesc key="elementRef"/>
            <specDesc key="anyElement"/>
            <specDesc key="classRef"/>
            <specDesc key="macroRef"/>
          </specList>
        </p>
        <p>
          An
          <gi>elementRef</gi>
          provides the name of an element which
      may appear at a certain point in a content model. An
          <gi>anyElement</gi>
          also asserts that an element may appear at a
      certain point in a content model, but rather than providing the
      name of a particular element type that may appear, any element
      regardless of its name may appear (and may have any attributes).
      A
          <gi>classRef</gi>
          provides the name of a model class, members
      of which may appear at a certain point in content model.
          <note place="bottom">
            The
            <gi>classRef</gi>
            element may be used to
      refer to attribute classes, but this should not be done within a
            <gi>content</gi>
            .
          </note>
          A
          <gi>macroRef</gi>
          provides the name
      of a predefined macro, the expansion of which is to be inserted
      at a certain point in a content model.
        </p>
        <p>
          These three elements are all members of an attribute class
      which provides attributes that further modify their significance
      as follows:
          <specList>
            <specDesc
              atts="minOccurs maxOccurs"
              key="att.repeatable"/>
          </specList>
        </p>
        <p>
          Additionally, three wrapper elements are provided to indicate
      whether the components listed as their children form a sequence,
      an alternation, or are interleaved:
          <specList>
            <specDesc key="sequence"/>
            <specDesc key="alternate"/>
            <specDesc key="interleave"/>
          </specList>
          Note, however, that current ODD processing software will
      not be able to convert a content model that uses
          <gi>interleave</gi>
          to a DTD. These
          <title>Guidelines</title>
          recommend against
      using
          <gi>interleave</gi>
          when generating XSD schemas, as not
      all cases of interleave can be expressed in XSD (especially
      those that are likely to be the most useful).
        </p>
        <p>
          These three wrapper elements are also members of
          <ident type="class">att.repeatable</ident>
          . References listed as
      children of
          <gi>sequence</gi>
          must appear in the order and
      cardinality specified whereas references listed as children
      of
          <gi>interleave</gi>
          may appear in any order. Only one of the 
      references listed as children of
          <gi>alternate</gi>
          may appear, although the
      cardinality of the
          <gi>alternate</gi>
          itself applies. Thus the
      following fanciful content model permits either any number of
          <gi>ptr</gi>
          elements (except zero) or any number of
          <gi>ref</gi>
          elements (except zero); at least one element must
      be present, but having both a
          <gi>ptr</gi>
          and a
          <gi>ref</gi>
          would be
      invalid.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-hd"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <elementRef
                  key="ptr"
                  maxOccurs="unbounded"
                  minOccurs="1"/>
                <elementRef
                  key="ref"
                  maxOccurs="unbounded"
                  minOccurs="1"/>
              </alternate>
            </content>
          </egXML>
          However, the following content model permits any number of
      either
          <gi>ptr</gi>
          or
          <gi>ref</gi>
          elements (except zero); one
      element must be present, and having both
          <gi>ptr</gi>
          elements
      and
          <gi>ref</gi>
          elements (even intermixed) would be valid.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-em"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate
                maxOccurs="unbounded"
                minOccurs="1">
                <elementRef key="ptr"/>
                <elementRef key="ref"/>
              </alternate>
            </content>
          </egXML>
        </p>
        <p>
          The
          <gi>sequence</gi>
          ,
          <gi>alternate</gi>
          , and
          <gi>interleave</gi>
          elements may be used in combination with great expressive power. For example, in
      the following example, which might be imagined as a clean
      replacement for the content of the
          <gi>choice</gi>
          element, one
      and only one of the element pairs
          <gi>sic</gi>
          and
          <gi>corr</gi>
          ,
          <gi>orig</gi>
          and
          <gi>reg</gi>
          , or
          <gi>abbr</gi>
          and
          <gi>expan</gi>
          is allowed, in each case only
      in the order specified.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <sequence>
                  <elementRef key="sic"/>
                  <elementRef key="corr"/>
                </sequence>
                <sequence>
                  <elementRef key="orig"/>
                  <elementRef key="reg"/>
                </sequence>
                <sequence>
                  <elementRef key="abbr"/>
                  <elementRef key="expan"/>
                </sequence>
              </alternate>
            </content>
          </egXML>
          In the above example, the alternation of element pairs must be
      encoded in the order specified (for example,
          <gi>sic</gi>
          and then
          <gi>corr</gi>
          ). In the next example, which also might be
      imagined as a clean replacement for the content of the
          <gi>choice</gi>
          element, this restriction is removed. That is,
      one and only one of the element pairs
          <gi>sic</gi>
          and
          <gi>corr</gi>
          ,
          <gi>orig</gi>
          and
          <gi>reg</gi>
          , or
          <gi>abbr</gi>
          and
          <gi>expan</gi>
          is allowed, but in each case the members
      of the pair may occur in either order.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <interleave>
                  <elementRef key="sic"/>
                  <elementRef key="corr"/>
                </interleave>
                <interleave>
                  <elementRef key="orig"/>
                  <elementRef key="reg"/>
                </interleave>
                <interleave>
                  <elementRef key="abbr"/>
                  <elementRef key="expan"/>
                </interleave>
              </alternate>
            </content>
          </egXML>
        </p>
        <p>
          This next example, which might be imagined as a
      clean replacement for the content of the
          <gi>person</gi>
          element, declares that the element must contain one
          <gi>persName</gi>
          element, either both
          <gi>birth</gi>
          and
          <gi>death</gi>
          elements (in that order) or a single
          <gi>floruit</gi>
          element, and one
          <gi>note</gi>
          element in any
      order:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE">
            <content>
              <interleave>
                <elementRef key="persName"/>
                <alternate
                  maxOccurs="1"
                  minOccurs="0">
                  <sequence>
                    <elementRef key="birth"/>
                    <elementRef key="death"/>
                  </sequence>
                  <elementRef key="floruit"/>
                </alternate>
                <elementRef key="note"/>
              </interleave>
            </content>
          </egXML>
          In the following example, which might be imagined as a clean
      replacement for the content of the
          <gi>address</gi>
          element, the
      encoder is given a choice of either:
          <list>
            <item>
              a single
              <gi>street</gi>
              followed by a single
              <gi>placeName</gi>
              followed by a single
              <gi>postCode</gi>
              followed by an optional
              <gi>country</gi>
              , or
            </item>
            <item>
              2, 3, or 4
              <gi>addrLine</gi>
              elements.
            </item>
          </list>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-lm"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <sequence>
                  <elementRef key="street"/>
                  <elementRef key="placeName"/>
                  <elementRef key="postCode"/>
                  <elementRef
                    key="country"
                    maxOccurs="1"
                    minOccurs="0"/>
                </sequence>
                <elementRef
                  key="addrLine"
                  maxOccurs="4"
                  minOccurs="2"/>
              </alternate>
            </content>
          </egXML>
        </p>
        <p>
          In addition to expressing where certain elements, members of
      a class of elements, or constructs matching a predefined macro
      may occur inside an element, a content model may permit a string
      of zero or more Unicode characters to occur at a certain point
      in the content model. This is indicated by supplying the element
          <gi>textNode</gi>
          within the
          <gi>content</gi>
          element.
          <specList>
            <specDesc key="textNode"/>
          </specList>
          If nothing but a
          <gi>textNode</gi>
          element is present inside a
          <gi>content</gi>
          element, valid instances of the element being
      defined may contain a sequence of zero or more Unicode
      characters, but may not contain any elements.
          <note place="bottom">
            This content model is not used very often in the
      TEI scheme. Because only Unicode characters are permitted, there
      is no way to record characters that are not (yet) represented in
      Unicode. Thus in TEI instead of
            <gi>textNode</gi>
            we often use a
      reference to
            <ident type="macro">macro.xtext</ident>
            which
      permits both Unicode characters and the
            <gi>g</gi>
            element.
          </note>
        </p>
      </div>
      <div xml:id="TDTAGCONT">
        <head>Defining Content Models: RELAX NG</head>
        <p>
          Element content models may also be defined using RELAX NG
      patterns. Here is a very simple example
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-sj"
            xml:lang="und"
            source="#UND">
            <content>
              <rng:text/>
            </content>
          </egXML>
          The element within whose specification element this
          <gi>content</gi>
          element appears will have a content model which
      is expressed in RELAX NG as
          <code>text</code>
          , using the RELAX
      NG namespace. This model will be copied unchanged to the output
      when RELAX NG schemas are being generated. When an XML DTD is
      being generated, an equivalent declaration (in this case
          <code>(#PCDATA)</code>
          ) will be output.
        </p>
        <p>
          Here is a more complex example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-qx"
            xml:lang="und"
            source="#UND">
            <content>
              <rng:group>
                <rng:ref name="fileDesc"/>
                <rng:zeroOrMore>
                  <rng:ref name="model.teiHeaderPart"/>
                </rng:zeroOrMore>
                <rng:optional>
                  <rng:ref name="revisionDesc"/>
                </rng:optional>
              </rng:group>
            </content>
          </egXML>
          This is the content model for the
          <gi>teiHeader</gi>
          element, expressed in the RELAX NG syntax, which
        again is copied unchanged to the output during schema generation. The equivalent DTD
          notation
        generated from this is
          <code>(fileDesc, (%model.teiHeaderPart;)*, revisionDesc?)</code>
          .
        </p>
        <p>
          The RELAX NG language does not formally distinguish element names, attribute names, class
          names, or
        macro names: all names are patterns which are handled in the same way, as the above example
          shows.
        Within the TEI scheme, however, different naming conventions are used to distinguish amongst
          the
        objects being named. Unqualified names (
          <code>fileDesc</code>
          ,
          <code>revisionDesc</code>
          ) are always
        element names. Names prefixed with
          <code>model.</code>
          or
          <code>att.</code>
          (e.g.
          <ident type="class">model.teiHeaderPart</ident>
          and
          <ident type="class">att.typed</ident>
          ) are always class names. In
        DTD language, classes are represented by parameter entities (
          <code>%model.teiHeaderPart;</code>
          in the
        above example); see further
          <ptr target="#ST"/>
          .
        </p>
        <p>
          The RELAX NG pattern names generated by an ODD processor by default include a special
          prefix, the
        default value for which is set using the
          <att>prefix</att>
          attribute on
          <gi>schemaSpec</gi>
          .
          <!--or
<gi>moduleSpec</gi> as appropriate. -->
          The purpose of this is to ensure that the pattern name
        generated is uniquely identified as belonging to a particular schema, and thus avoid name
          clashes. For
        example, in a RELAX NG schema combining the TEI element
          <gi>ident</gi>
          with another element called
          <gi>ident</gi>
          from some other vocabulary, the former will be defined by a pattern called
          <code>TEI_ident</code>
          rather than simply
          <code>ident</code>
          . Most of the time, this behaviour is
        entirely transparent to the user; the one occasion when it is not will be where a content
          model
        (expressed using RELAX NG syntax) needs explicitly to reference either the TEI
          <gi>ident</gi>
          or the
        other one. In such a situation, the
          <att>autoPrefix</att>
          attribute on
          <gi>content</gi>
          may be used.
        For example, suppose that we wish to define a content model for
          <gi>term</gi>
          which permits either a
        TEI
          <gi>ident</gi>
          or the
          <gi>ident</gi>
          defined by some other vocabulary. A suitable content model
        would be generated from the following
          <gi>content</gi>
          element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-ww"
            xml:lang="und"
            source="#UND">
            <content autoPrefix="false">
              <rng:choice>
                <rng:ref name="TEI_ident"/>
                <rng:ref name="ident"/>
              </rng:choice>
            </content>
          </egXML>
        </p>
      </div>
    </div>
    <div xml:id="TDTAGCONS">
      <head>Additional Constraints</head>
      <p>
        In addition to the
        <gi>content</gi>
        element, a set of general
        <gi>constraintSpec</gi>
        elements can be
        used to express rules about the validity of an element. Like some other specification
        elements, they
        are identifiable (using the
        <att>ident</att>
        attribute) in order that a TEI customization may
        override, delete, or change them individually. Each
        <gi>constraintSpec</gi>
        can be expressed in any
        notation which is found useful; the notation used must be recorded using the
        <att>scheme</att>
        attribute.
      </p>
      <p>
        Schematron is an ISO standard (
        <ref target="#ISO-19757-3">ISO/IEC 19757-3:2006</ref>
        ) that defines a
        simple XML vocabulary for an
        <soCalled>assertion language</soCalled>
        which provides a powerful way of
        expressing constraints on the content of any XML document in addition to those provided by
        other
        schema languages. Such constraints can be embedded within a TEI schema
        specification — including
        a TEI customization specification — using the methods exemplified in this chapter.
        <note place="bottom">
          Indeed, these
          <title>Guidelines</title>
          themselves include many additional constraints
        which are expressed in the ISO Schematron language using this mechanism. A conformant TEI
          document
        should respect these constraints, although automatic validation of them may not be possible
          for all
        processors.
        </note>
        An ODD processor will typically process any
        <gi>constraintSpec</gi>
        elements in a TEI
        specification whose
        <att>scheme</att>
        attribute indicates that they are expressed in Schematron to
        create an ISO Schematron schema which may be used to validate document instances. The ISO
        Schematron
        schema may be a free-standing document, or may be embedded in the RELAX NG schema output of
        the ODD
        processor.
      </p>
      <p>
        Constraints are generally used to model local rules which may be outside the scope of the
        target
        schema language. For example, in earlier versions of these Guidelines several constraints on
        the usage
        of the attributes of the TEI element
        <gi>relation</gi>
        were expressed informally as follows:
        <q>
          only
          one of the attributes
          <att>active</att>
          and
          <att>mutual</att>
          may be supplied; the attribute
          <att>passive</att>
          may be supplied only if the attribute
          <att>active</att>
          is supplied.
        </q>
        . In the
        current version of the Guidelines, constraint specifications expressed as Schematron rules
        have been
        added, as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ah">
          <constraintSpec
            ident="ref-or-key-or-name"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:assert test="@ref or @key or @name">
                  One of the attributes @name, @ref, or @key must be supplied.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec
            ident="active-mutual"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report test="@active and @mutual">
                  Only one of the attributes @active and @mutual may be supplied.
                </sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec
            ident="active-passive"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report test="@passive and not(@active)">
                  the attribute @passive may be supplied only if the attribute @active is supplied.
                </sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>
        Note that the
        <q>tei:</q>
        prefix needs to be bound to the TEI
      namespace using the Schematron language
        <gi scheme="Schematron">ns</gi>
        element. This can be done using the
        <gi>constraintDecl</gi>
        element, which may appear in either the
        <gi>encodingDesc</gi>
        or
        <gi>schemaSpec</gi>
        element. A
        <gi>constraintDecl</gi>
        contains declarations specific to all
      the
        <gi>constraintSpec</gi>
        elements in the current TEI document
      whose
        <att>scheme</att>
        matches that of the
        <gi>constraintDecl</gi>
        .
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          source="#NONE">
          <constraintDecl
            queryBinding="xslt3"
            scheme="schematron">
            <sch:ns
              prefix="tei"
              uri="http://www.tei-c.org/ns/1.0"/>
            <sch:ns
              prefix="xi"
              uri="http://www.w3.org/2001/XInclude"/>
            <sch:let
              name="edition"
              value="substring-before( /*/tei:teiHeader//tei:editionStmt/tei:edition/@n, '.')"/>
            <sch:let
              name="uses_old_encoding"
              value="$edition cast as xs:integer lt 3"/>
          </constraintDecl>
        </egXML>
        In this example the Schematron query language binding is set (to
        <val>xslt3</val>
        ) for use by a Schematron processor, two
      namespace prefixes are bound to namespace URIs for later use within
        <gi>constraint</gi>
        elements, and the
        <code>$uses_old_encoding</code>
        variable is set (to either
        <code>true()</code>
        or
        <code>false()</code>
        ) so that Schematron
      assertions elsewhere in the TEI document can easily test whether
      the edition number of the document being checked is 3 or more. (Presumably
      in this project there are minor encoding differences between the older
      and newer editions which do not merit an entirely different
      schema, but do merit the occasional different constraint.)
      </p>
      <p>
        The following two examples are written presuming that the
        <gi>constraintDecl</gi>
        above is in force, that is that the
      Schematron processor will use an
        <val>xslt3</val>
        binding, that
        <q>tei:</q>
        is bound to the TEI namespace, that
        <q>xi:</q>
        is
      bound to the XInclude namespace, and that the variable
        <code>$uses_old_encoding</code>
        is defined as a boolean. The
      first example models the constraint that a TEI
        <gi>div</gi>
        must
      contain either no subdivisions or at least two of them, with the
      added complication that larger subdivisions are provided as
      separate
        <name>
          sect
          <emph>NN</emph>
          .xml
        </name>
        files read in
      using XInclude:
        <egXML xmlns="http://www.tei-c.org/ns/Examples">
          <constraintSpec
            ident="subclauses"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:div">
                <sch:report test="count( tei:div | xi:include[ contains( @href, 'sect') ] ) eq 1">
                  If it contains any
                subdivisions, a division must contain at least two of them.
                </sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
        The second example demonstrates that Schematron rules are also useful
      where an application needs to enforce rules on attribute values,
      in this case checking that various types of
        <gi>title</gi>
        are provided
      in the TEI header:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ew">
          <constraintSpec
            ident="introtitle"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader">
                <sch:assert test="tei:fileDesc/tei:titleStmt/tei:title[@type='introductory']">
                  An introductory component of the title is expected.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
          <constraintSpec
            ident="maintitle"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader[ $uses_old_encoding ]">
                <sch:assert test="tei:fileDesc/tei:titleStmt/tei:title[@type eq 'main']">
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
              <sch:rule context="tei:teiHeader[ not( $uses_old_encoding ) ]">
                <sch:assert test="tei:fileDesc/tei:titleStmt/tei:title[ not( @type eq 'sub' ) ]">
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>
        As a further example, Schematron may be used to enforce rules applicable to a TEI document
        which is
        going to be rendered into accessible HTML, for example to check that some sort of content is
        available
        from which the
        <att scheme="HTML">alt</att>
        attribute of an HTML
        <gi scheme="HTML">img</gi>
        can be
        created:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-wn">
          <constraintSpec
            ident="alt"
            scheme="schematron">
            <constraint>
              <sch:pattern id="altTags">
                <sch:rule context="tei:figure">
                  <sch:assert test="tei:figDesc or tei:head">
                    You should provide information in a &lt; figure> from
                    which we can construct an @alt attribute in HTML.
                  </sch:assert>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
        Schematron rules can also be used to enforce other HTML accessibility rules about
        tables; note here
        the use of a report and an assertion within one pattern:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ym">
          <constraintSpec
            ident="tables"
            scheme="schematron">
            <constraint>
              <sch:pattern id="Tables">
                <sch:rule context="tei:table">
                  <sch:assert test="tei:head">
                    A &lt; table &gt; should have a caption, using a &lt; head &gt; element.
                  </sch:assert>
                  <sch:report test="parent::tei:body">
                    Do not use tables to lay out the document body.
                  </sch:report>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>
        Constraints can be expressed using any convenient language.
      The following example uses a pattern matching language called
      SPITBOL to express the requirement that title and author should
      be different.
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-gy">
          <constraintSpec
            ident="title_ne_author"
            scheme="SPITBOL">
            <constraint>
              (output = leq(title,author) "title and author cannot be the same")
            </constraint>
          </constraintSpec>
        </egXML>
        Note that the value of
        <att>scheme</att>
        is
        <val>SPITBOL</val>
        . In order to properly constrain and
        document the values of
        <att>scheme</att>
        used in their
        customization file, a project may wish to create a
        customization that (among other things) adds and explains this
        value for use in validating their customization file. Thus
        using schemes other than those provided for by the TEI
        (currently only
        <val>schematron</val>
        ) may require somewhat
        more effort when creating a customization file. Such private
        schemes will generally be even more problematic on
        implementation of the constraints themselves, as it may
        require significant programming work. The TEI only provides
        this capability for the suggested value
        (
        <val>schematron</val>
        ).
      </p>
    </div>
    <div
      xml:id="TDATT"
      type="div3">
      <head>Attribute List Specification</head>
      <p>
        The
        <gi>attList</gi>
        element is used to document information about a collection of attributes, either
        within an
        <gi>elementSpec</gi>
        , or within a
        <gi>classSpec</gi>
        . An attribute list can be organized
        either as a group of attribute definitions, all of which are understood to be available, or
        as a
        choice of attribute definitions, of which only one is understood to be available. An
        attribute list
        may thus contain nested attribute lists.
      </p>
      <p>
        The attribute
        <att>org</att>
        is used to indicate whether its child
        <gi>attDef</gi>
        elements are all
        to be made available, or whether only one of them may be used. For example, the attribute
        list for the
        element
        <gi>moduleRef</gi>
        contains a nested attribute list to indicate that either the
        <att>include</att>
        or the
        <att>except</att>
        attribute may be supplied, but not both:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDATT-egXML-op"
          xml:lang="und"
          source="#UND"
          valid="feasible">
          <attList>
            <!-- other attribute definitions here -->
            <attList org="choice">
              <attDef ident="include">
                <!-- definition for the include attribute -->
              </attDef>
              <attDef ident="except">
                <!-- definition for the except attribute -->
              </attDef>
            </attList>
          </attList>
        </egXML>
      </p>
      <p>
        The
        <gi>attDef</gi>
        element is used to document a single attribute, using an appropriate selection
        from the common elements already mentioned and the following
        <!--which are specific to attributes-->
        :
        <specList>
          <specDesc
            atts="usage"
            key="attDef"/>
          <specDesc
            atts="minOccurs maxOccurs"
            key="datatype"/>
          <specDesc key="dataRef"/>
          <specDesc key="defaultVal"/>
          <specDesc key="valDesc"/>
          <specDesc key="valList"/>
          <specDesc key="valItem"/>
        </specList>
      </p>
      <p>
        The
        <gi>attList</gi>
        within an
        <gi>elementSpec</gi>
        is used to specify only the attributes which are
        specific to that particular element. Instances of the element may carry other attributes
        which are
        declared by the classes of which the element is a member. These extra attributes, which are
        shared by
        other elements, or by all elements, are specified by an
        <gi>attList</gi>
        contained within a
        <gi>classSpec</gi>
        element, as described in section
        <ptr target="#TDCLA"/>
        below.
      </p>
      <div
        xml:id="TD-datatypes"
        type="div4">
        <head>Datatypes</head>
        <p>
          The
          <soCalled>datatype</soCalled>
          (i.e. the kind of value) for an attribute may be specified using
          the elements
          <gi>datatype</gi>
          and
          <gi>dataRef</gi>
          . A datatype may be defined in any of the
          following three ways:
          <list>
            <item>
              by reference to an existing TEI datatype definition, itself defined by a
              <gi>dataSpec</gi>
              ;
            </item>
            <item>
              by use of its name in
              <ref target="#XSD2">
                XML Schema
            Part 2: Datatypes Second Edition
              </ref>
              , the widely used
            datatype library maintained by the W3C as part of
            the definition of its schema language;
            </item>
            <item>by referencing its URI within some other datatype library.</item>
          </list>
          The TEI defines a number of datatypes, each with an identifier beginning
          <code>teidata.</code>
          , which are used in preference to the datatypes available natively from a
          target schema such as RELAX NG or W3C Schema since the facilities provided by different
          schema
          languages vary so widely. The TEI datatypes available are described in section
          <ptr target="#DTYPES"/>
          above. Note that each is, of necessity, mapped eventually to an externally defined
          datatype such
          as W3C Schema's
          <ident>text</ident>
          or
          <ident>name</ident>
          , possibly combined to give more
          expressivity, or constrained to a particular defined usage.
        </p>
        <p>
          It is possible to reference a W3C schema datatype directly using
          <att>name</att>
          . In this case, 
          the child
          <gi>dataFacet</gi>
          can be used instead of
          <att>restriction</att>
          to set W3C schema compliant 
          restrictions on the datatype. A
          <gi>dataFacet</gi>
          is particularly useful for restrictions that can be difficult to impose and to read as a 
          regular expression pattern.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-wq"
            source="#UND">
            <dataRef name="decimal">
              <dataFacet
                name="maxInclusive"
                value="360.0"/>
              <dataFacet
                name="minInclusive"
                value="-360.0"/>
            </dataRef>
          </egXML>
          Note that restrictions are either expressed with
          <att>restriction</att>
          or
          <gi>dataFacet</gi>
          , never both.
        </p>
        <p>
          A datatype may be used to constrain the textual content of
        an element, rather than the value of an attribute. But because
        they are intended for use in defining ranges of attribute
        values, datatypes may not contain elements or attributes.
        </p>
        <p>
          The attributes
          <att>minOccurs</att>
          and
          <att>maxOccurs</att>
          are available for the case where an
        attribute may take more than one value of the type
        specified. For example, the
          <att>columns</att>
          attribute of
        the
          <gi>layout</gi>
          element can have one or two non-negative
        integers as its value:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-vm">
            <attDef ident="columns">
              <gloss
                xml:lang="en"
                versionDate="2007-06-12">
                columns
              </gloss>
              <desc
                xml:lang="en"
                versionDate="2005-01-14">
                specifies the number of columns per page
              </desc>
              <datatype
                maxOccurs="2"
                minOccurs="1">
                <dataRef key="teidata.count"/>
              </datatype>
              <remarks
                xml:lang="en"
                versionDate="2017-07-09">
                <p>
                  If a single number is given, all pages referenced
                have this number of columns. If two numbers are given,
                the number of columns per page varies between the
                values supplied. Where
                  <att>columns</att>
                  is omitted
                the number is assumed to be
                  <val>1</val>
                  .
                </p>
              </remarks>
            </attDef>
          </egXML>
          indicating that the
          <att>target</att>
          attribute may take any number of values, each being of the
          same datatype, namely the TEI data specification
          <ident>teidata.pointer</ident>
          . As is usual in XML,
          multiple values for a single attribute are separated by one or more white space
          characters. Hence,
          values such as
          <code>#a #b #c</code>
          or
          <code><![CDATA[http://example.org
            http://www.tei-c.org/index.xml]]></code>
          may be supplied.
          <!-- add discussion of string vs multiple tokens? -->
        </p>
      </div>
      <div
        xml:id="TDATTvs"
        type="div4">
        <head>Value Specification</head>
        <p>
          The
          <gi>valDesc</gi>
          element may be used to describe constraints on data content in an informal
          way: for example
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-hn">
            <valDesc>
              must point to another
              <gi>align</gi>
              element logically preceding this one.
            </valDesc>
          </egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-yt">
            <valDesc>
              Values should be Library of Congress
              subject headings.
            </valDesc>
          </egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-dn">
            <valDesc>
              A bookseller's surname, taken from the list
              in
              <title>Pollard and Redgrave</title>
            </valDesc>
          </egXML>
        </p>
        <p>
          Constraints expressed in this way are purely documentary; to enforce them, the
          <gi>constraintSpec</gi>
          element described in section
          <ptr target="#TDTAGCONS"/>
          must be used. For
          example, to specify that an imaginary attribute
          <att scheme="imaginary">ageAtDeath</att>
          must take
          positive integer values less than 150, the datatype
          <ident type="datatype">teidata.numeric</ident>
          might be used in combination with a
          <gi>constraintSpec</gi>
          such as the following:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-ua">
            <attDef ident="ageAtDeath">
              <desc>age in years at death</desc>
              <datatype>
                <dataRef key="teidata.count"/>
              </datatype>
              <constraintSpec
                ident="lessThan150"
                scheme="schematron">
                <constraint>
                  <sch:rule context="@ageAtDeath">
                    <sch:assert test=". le 150">
                      Age at death must be an integer less than 150.
                    </sch:assert>
                  </sch:rule>
                </constraint>
              </constraintSpec>
            </attDef>
          </egXML>
        </p>
        <p>
          The elements
          <gi>altIdent</gi>
          ,
          <gi>equiv</gi>
          ,
          <gi>gloss</gi>
          and
          <gi>desc</gi>
          may all be used in
          the same way as they are elsewhere to describe fully the meaning of a coded value, as in
          the
          following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-do">
            <valItem ident="dub">
              <altIdent xml:lang="fr">dou</altIdent>
              <equiv name="unknown"/>
              <gloss>dubious</gloss>
              <desc>used when the application of this element is doubtful or uncertain</desc>
            </valItem>
          </egXML>
        </p>
        <p>
          Where all the possible values for an attribute can be enumerated, the datatype
          <ident>teidata.enumerated</ident>
          should be used, together with a
          <gi>valList</gi>
          element
          specifying the values and their significance, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-iy">
            <valList type="closed">
              <valItem ident="req">
                <gloss>required</gloss>
              </valItem>
              <valItem ident="rec">
                <gloss>recommended</gloss>
              </valItem>
              <valItem ident="opt">
                <gloss>optional</gloss>
              </valItem>
            </valList>
          </egXML>
          Note the use of the
          <gi>gloss</gi>
          element here to explain the otherwise less than obvious meaning
          of the codes used for these values. Since this value list specifies that it is of type
          <val>closed</val>
          , only the values enumerated are legal, and an ODD processor will typically
          enforce these constraints in the schema fragment generated.
        </p>
        <p>
          The
          <gi>valList</gi>
          element can also be used to provide illustrative examples of the kinds of
          values expected without listing all of them. In such cases the
          <att>type</att>
          attribute will have
          the value
          <val>open</val>
          , as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-bx">
            <attDef
              ident="type"
              usage="opt">
              <desc
                xml:lang="en"
                versionDate="2005-01-14">
                characterizes the movement, for example as an
                entrance or exit.
              </desc>
              <desc
                xml:lang="ko"
                versionDate="2007-12-20">
                예를 들어 입장 또는 퇴장과 같은, 이동의 특성을 기술한다.
              </desc>
              <datatype>
                <dataRef key="teidata.enumerated"/>
              </datatype>
              <valList type="open">
                <valItem ident="entrance">
                  <desc
                    xml:lang="en"
                    versionDate="2007-06-27">
                    character is entering the stage.
                  </desc>
                  <desc
                    xml:lang="ko"
                    versionDate="2007-12-20">
                    등장인물이 무대에 등장하고 있다.
                  </desc>
                </valItem>
                <valItem ident="exit">
                  <desc
                    xml:lang="en"
                    versionDate="2007-06-27">
                    character is exiting the stage.
                  </desc>
                  <desc
                    xml:lang="ko"
                    versionDate="2007-12-20">
                    등장인물이 무대에서 퇴장하고 있다.
                  </desc>
                </valItem>
                <valItem ident="onStage">
                  <desc
                    xml:lang="en"
                    versionDate="2007-07-04">
                    character moves on stage
                  </desc>
                  <desc
                    xml:lang="ko"
                    versionDate="2007-12-20">
                    등장인물이 무대에서 이동한다.
                  </desc>
                </valItem>
              </valList>
            </attDef>
          </egXML>
          The datatype will be
          <ident type="datatype">teidata.enumerated</ident>
          in either case.
        </p>
        <p>
          The
          <gi>valList</gi>
          or
          <gi>dataRef</gi>
          elements may also be used (as a child of the
          <gi>content</gi>
          element) to put constraints on the permitted content of an element, as noted at
          <ptr target="#TDTAGCONT"/>
          . This use is not however supported by all schema languages, and is
          therefore not recommended if support for non-RELAX NG systems is a consideration.
        </p>
      </div>
      <!-- removed this section since it adds little to the existing examples, and we are likely to change list/@type values in the near future. removed discussion of alternated attributes also since it would be better done in pure ODD -->
      <!-- div type="div4" xml:id="TDATTex"><head>Examples</head>
<p>The following <gi>attList</gi> demonstrates some of the
possibilities; for more detailed examples, consult the tagged version of
the reference material in these Guidelines.

<egXML xmlns="http://www.tei-c.org/ns/Examples"><attList>
    <attDef ident="type">
      <desc>describes the form of the list.</desc>
      <datatype><rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/></datatype>
      <defaultVal>simple</defaultVal>
      <valList type="semi">
        <valItem ident="ordered">
          <desc>list items are numbered or lettered. </desc>
        </valItem>
        <valItem ident="bulleted">
          <desc>list items are marked with a bullet or other 
                 typographic device. </desc>
        </valItem>
        <valItem ident="simple">
          <desc>list items are not numbered or bulleted.</desc>
        </valItem>
        <valItem ident="gloss">
          <desc>each list item glosses some term or
            concept, which is given by a label element preceding
           the list item.</desc>
        </valItem>
      </valList>
      <remarks>
        <p>The formal syntax of the element declarations allows
        <gi>label</gi> tags to be omitted from lists tagged <tag>list
        type="gloss"</tag>; this is however a semantic error.</p>
      </remarks>
    </attDef>
  </attList> </egXML>
 </p>
<p>In the following example, the <att>org</att> attribute is used to
indicate that instances of the element concerned may bear either a
<att scheme="imaginary">bar</att> attribute or a <att
scheme="imaginary">baz</att> attribute, but not both. The <att
scheme="imaginary">bax</att> attribute is always available: <egXML xml:lang="und"
xmlns="http://www.tei-c.org/ns/Examples"><attList>
<attDef ident="bax">
  <datatype>
    <rng:text/>
  </datatype>
 
</attDef>
<attList org="choice">
<attDef ident="bar">
  <datatype>
    <rng:text/>
  </datatype>

</attDef>
<attDef ident="baz">
  <datatype>
    <rng:text/>
  </datatype>
  
</attDef>
</attList>  
</attList>
</egXML>
</p>
</div-->
    </div>
    <div xml:id="TDPM">
      <head>Processing Models</head>
      <p>
        As far as possible, the TEI defines elements and their attributes in a way which is entirely
        independent of their subsequent processing, since its intention is to maximize the
        reusability of
        encoded documents and their use in multiple contexts. Nevertheless, it can be very useful to
        specify
        one or more possible models for such processing, both to clarify the intentions of the
        encoder, and to
        provide default behaviours for a software engineer to implement when documents conforming to
        a
        particular TEI customization are processed. To that end, the following elements may be used
        to
        document one or more
        <term>processing models</term>
        for a given element.
        <specList>
          <specDesc key="model"/>
          <specDesc key="modelGrp"/>
          <specDesc key="modelSequence"/>
        </specList>
      </p>
      <p>
        One or more of these elements may appear directly within an element specification to define
        the
        processing anticipated for that element, more specifically how it should be processed to
        produce the
        kind of output indicated by the
        <att>output</att>
        attribute. Where multiple such elements appear
        directly within an
        <gi>elementSpec</gi>
        , they are understood to document mutually exclusive processing
        models, possibly for different outputs or applicable in different
        contexts. Alternatively, the
        <gi>modelGrp</gi>
        element may be used to group alternative
        <gi>model</gi>
        elements intended for a
        single kind of output. The
        <gi>modelSequence</gi>
        element is provided for the case where a sequence of
        models is to be processed, functioning as a single unit.
      </p>
      <p>
        A processing model suggests how a given element may be transformed to produce one or more
        outputs.
        The model is expressed in terms of
        <term>behaviours</term>
        and
        <term>parameters</term>
        , using
        high-level formatting concepts familiar to software engineers and web designers, such as
        <soCalled>block</soCalled>
        or
        <soCalled>inline</soCalled>
        . As such, it has a different purpose from
        existing TEI mechanisms for documenting the appearance of source materials, such as the
        global
        attributes
        <att>rend</att>
        ,
        <att>rendition</att>
        and
        <att>style</att>
        , described in sections
        <ptr target="#HD57-1"/>
        and
        <ptr target="#COHQW"/>
        . It does not necessarily describe anything present in
        the original source, nor does it necessarily represent its original structure or
        semantics. A
        processing model is a template description, which may be used to simplify the task of
        producing or
        customizing the stylesheets needed by a formatting engine or any other form of processor.
      </p>
      <div
        xml:id="TDPMPM"
        type="div3">
        <head>The TEI processing model</head>
        <p>
          The
          <gi>model</gi>
          element is used to document the processing model intended for a particular
          element in an abstract manner, independently of its implementation in whatever processing
          language
          is chosen. This is achieved by means of the following attributes and elements:
          <specList>
            <specDesc
              atts="predicate behaviour output useSourceRendition cssClass"
              key="model"/>
            <specDesc
              atts="scope"
              key="outputRendition"/>
          </specList>
          The mandatory
          <att>behaviour</att>
          attribute defines in broad terms how an element
          should be processed, for example as a block or as an inline element. The optional
          <att>predicate</att>
          attribute may be used to specify a subset of contexts in which this model
          should be applicable: for example, an element might be treated as a block element in some
          contexts,
          but not in others. The
          <att>output</att>
          attribute supplies a name for the output for which this
          model is intended, for example for screen display, for a printed reading copy, for a
          scholarly
          publication, etc. The way in which an element should be rendered is declared independently
          of its
          behaviour, using either the attribute
          <att>useSourceRendition</att>
          or the element
          <gi>outputRendition</gi>
          . These Guidelines recommend that
          <gi>outputRendition</gi>
          be expressed
          using the W3C Cascading Stylesheet Language (CSS), but other possibilities are not
          excluded. The
          particular language used may be documented by means of the
          <gi>styleDefDecl</gi>
          element described
          in
          <ptr target="#HD57-1a"/>
          .
          <!-- version? reference ? -->
        </p>
      </div>
      <div
        xml:id="TDPMOR"
        type="div3">
        <head>Output Rendition</head>
        <p>
          Here is a simple example of a processing model which might be included in the
          specification for an
          element such as
          <gi>hi</gi>
          or
          <gi>foreign</gi>
          . The intent is that these elements should be
          presented inline using an italic font.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-xq">
            <model behaviour="inline">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
          If the
          <gi>rendition</gi>
          element, or the attributes
          <att>style</att>
          ,
          <att>rend</att>
          , or
          <att>rendition</att>
          have already been used in the source document to indicate elements that were
          originally rendered in italic, and we wish simply to follow this in our processing, then
          there is no
          need to include an
          <gi>outputRendition</gi>
          element, and the attribute
          <att>useSourceRendition</att>
          could be used as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-su"
            source="#UND">
            <model
              behaviour="inline"
              useSourceRendition="true"/>
          </egXML>
          Any rendition information present in the source document will be ignored unless the
          <att>useSourceRendition</att>
          attribute has the value
          <val>true</val>
          . If that is the case, then
          such information will be combined with any rendition information supplied by the
          <gi>outputRendition</gi>
          element. For example, using CSS, an element which appears in the source
          as follows
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-zu">
            <hi style="font-weight:bold;">this is in bold</hi>
          </egXML>
          would appear in bold and italic if processed by the following model
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-tr">
            <model
              behaviour="inline"
              useSourceRendition="true">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
        </p>
      </div>
      <div
        xml:id="TDPMCC"
        type="div3">
        <head>CSS Class</head>
        <p>
          In a typical workflow processing TEI documents for display on the web, a system designer
          will often
          wish to use an externally defined CSS stylesheet. The
          <att>cssClass</att>
          attribute simplifies the
          task of maintaining compatibility amongst the possibly many applications using such a
          stylesheet and
          also enables a TEI application to specify the names of classes to be used for particular
          processing
          models. For example, supposing that the associated CSS stylesheet includes a CSS class
          called
          <ident>labeled-list</ident>
          , the following processing model might be used to request it be used
          for
          <gi>list</gi>
          elements containing a child
          <gi>label</gi>
          element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-pr"
            source="#UND">
            <elementSpec
              ident="list"
              mode="change">
              <model
                behaviour="list"
                cssClass="labeled-list"
                predicate="label">
                <!-- ... -->
              </model>
            </elementSpec>
          </egXML>
        </p>
        <p>
          In the following example, a table will be formatted using renditional information provided
          in the
          source if that is available, or by an external stylesheet, using one of the CSS classes
          specified,
          if it is not:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-zu"
            source="#UND">
            <elementSpec
              ident="table"
              mode="change">
              <!-- Preserve original rendition for tables which contain @rendition hints -->
              <model
                behaviour="table"
                predicate=".//row/@rendition or .//cell/@rendition"
                useSourceRendition="true"/>
              <!-- Use bootstrap for default table styling -->
              <model
                behaviour="table"
                cssClass="table table-hover table-bordered"
                useSourceRendition="true"/>
            </elementSpec>
          </egXML>
        </p>
        <p>
          As discussed further below, the input data available to a processing model is by default
          the
          content of the element being processed, together with its child nodes.
        </p>
        <!--  <p> From a workflow point of view, a web designer would usually prepare external CSS to
          style HTML output. To provide means to specify persistent class names that can be reused
          across models and for both static and dynamic content in a consistent way, a
            <att>cssClass</att> attribute is available on a <gi>model</gi>. Value passed via
            <att>cssClass</att> should contain a name, or multiple names, of CSS classes to be
          passed through to the output. It is understood that definitions for these class names will
          be provided in an external stylesheet.-->
        <!-- Just imagine you have to tell your designer to adjust all his neatly organised stuff to the arbitrary, non-telling class names produced by the PM.
          to specify persistent and human/designer-friendly class names to be passed through to the output
          the intention that designer can specify necessary styling in static css
          Also, in a real-world app you'll have a mix of static and dynamic content, and you want to reuse your classes for both in a consistent way.
           -->
        <!-- Here is an example of a processing model for table elements using <att>cssClass</att>. The
          intent is that if there are informations on source formatting preserved in
            <att>rendition</att> attributes on table rows or cells, these should be applied, but
          otherwise classes from Bootstrap framework should be used to provide pretty formatting for
          tables. <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec mode="change" ident="table">
              <!-\- Preserve original rendition for tables which contain @rendition hints -\->
              <model predicate=".//row/@rendition or .//cell/@rendition" behaviour="table"
                useSourceRendition="true"/>
              <!-\- Use bootstrap for default table styling -\->
              <model behaviour="table" useSourceRendition="true"
                cssClass="table table-hover table-bordered"/>
            </elementSpec>
          </egXML>
        </p>-->
      </div>
      <div
        xml:id="TDPMMC"
        type="div3">
        <head>Model Contexts and Outputs</head>
        <p>
          Sometimes different processing models are required for the same element in different
          contexts. For
          example, we may wish to process the
          <gi>quote</gi>
          element as an inline italic element when it
          appears inside a
          <gi>p</gi>
          element, but as an indented block when it appears elsewhere. To achieve
          this, we need to change the specification for the
          <gi>quote</gi>
          element to include two
          <gi>model</gi>
          elements as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-aq">
            <elementSpec
              ident="quote"
              mode="change">
              <model
                behaviour="inline"
                predicate="ancestor::p">
                <outputRendition>font-style: italic;</outputRendition>
              </model>
              <model behaviour="block">
                <outputRendition>left-margin: 2em;</outputRendition>
              </model>
            </elementSpec>
          </egXML>
          As noted above, these two models are mutually exclusive. The first processing model will
          be used
          only for
          <gi>quote</gi>
          elements which match the XPath expression given as value for the
          <att>predicate</att>
          attribute. All other element occurrences will use the second processing
          model.
        </p>
        <p>
          When, as here, multiple behaviours are required for the same element, it will often be the
          case
          that the appropriate processing will depend on the context. It may however be the case
          that the
          choice of an appropriate model will be made on the basis of the intended output. For
          example, we
          might wish to define quite different behaviours when a document is to be displayed on a
          mobile
          device and when it is to be displayed on a desktop screen. Different behaviours again
          might be
          specified for a print version intended for the general reader, and for a print version
          aimed at the
          technical specialist.
        </p>
        <p>
          The
          <gi>modelGrp</gi>
          element can be used to group together all the processing models which have in
          common a particular intended output, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-cj">
            <modelGrp output="mobile">
              <model
                behaviour="inline"
                predicate="@rend='inline'">
                <outputRendition>font-size: 7pt;</outputRendition>
              </model>
              <model
                behaviour="block"
                predicate="@rend='block'">
                <outputRendition>text-color: red;</outputRendition>
              </model>
            </modelGrp>
            <modelGrp output="print">
              <model
                behaviour="inline"
                predicate="@rend='inline'">
                <outputRendition>font-size: 12pt;</outputRendition>
              </model>
              <model
                behaviour="block"
                predicate="@rend='block'"
                useSourceRendition="true">
                <outputRendition>text-align: center;</outputRendition>
              </model>
            </modelGrp>
          </egXML>
        </p>
      </div>
      <div
        xml:id="TDPMMB"
        type="div3">
        <head>Behaviours and their parameters</head>
        <p>
          In the examples above we have used without explanation or definition two simple
          <term>behaviours</term>
          :
          <ident>inline</ident>
          and
          <ident>block</ident>
          , but many other behaviours
          are possible. A list of recommended behaviour names forms part of the specification for
          the element
          <gi>model</gi>
          . A processing model can specify any named behaviour, some of which have additional
          <term>parameters</term>
          . The
          <ident>parameters</ident>
          of a
          <ident>behaviour</ident>
          resemble the
          arguments of a function in many programming languages: they provide names which can be
          used to
          distinguish particular parts of the input data available to the process used to implement
          the
          behaviour in question.
        </p>
        <p>
          The following elements are used to represent and to define parameters:
          <specList>
            <specDesc
              atts="name"
              key="param"/>
            <specDesc key="paramList"/>
            <specDesc key="paramSpec"/>
          </specList>
        </p>
        <p>
          By default, a processor implementing the TEI processing model for a particular element has
          available to it as input data the content of the element itself, and all of its
          children. One or
          more
          <gi>param</gi>
          elements may be supplied within a
          <gi>model</gi>
          element to specify
          <term>parameters</term>
          which modify this, either by selecting particular parts of the default
          input data, or by selecting data which would not otherwise be available. In either
          case, the value
          supplied for the parameter is given as an XPath expression, evaluated with respect to the
          element
          node being processed. An arbitrary name (defined in the corresponding
          <gi>paramSpec</gi>
          ) is also
          supplied to a processor to identify each parameter.
        </p>
        <p>
          For example, an element such as the TEI
          <gi>ref</gi>
          element will probably be associated with a
          processing model which treats it as a hyperlink. But a hyperlink (in most
          implementations) often has
          two associated pieces of information: the address indicated, and some textual content
          serving to
          label the link . In HTML, the former is provided as value of the
          <att scheme="HTML">href</att>
          element, and the latter by the content of an
          <gi scheme="HTML">a</gi>
          element. In the following
          processing model we define a behaviour called
          <ident>link</ident>
          , which will use whatever is
          indicated by the parameter called
          <ident>uri</ident>
          <!--, and the latter by a parameter
          called <ident>content</ident>, both of which are -->
          to provide the former, while the latter is provided by the content of the
          <gi>ref</gi>
          element itself:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-uz"
            source="#UND">
            <elementSpec
              ident="ref"
              mode="add">
              <model behaviour="link">
                <param
                  name="uri"
                  value="@target"/>
                <param
                  name="content"
                  value="."/>
              </model>
            </elementSpec>
          </egXML>
          The
          <att>value</att>
          attribute of a
          <gi>param</gi>
          element supplies an XPath expression that
          indicates where the required value may be found. The context for this XPath is the element
          which is
          being processed; hence in this example, the
          <ident>uri</ident>
          parameter takes the value of the
          <att>target</att>
          attribute on the
          <gi>ref</gi>
          element being processed. The
          <ident>content</ident>
          parameter indicates that the content of that
          <gi>ref</gi>
          element should be provided as its value. (This parameter is not
          strictly necessary, since by default the whole content of the element being processed is
          always available to a processor, but
          supplying it in this way makes the procedure more explicit).
        </p>
        <p>
          All the parameters available for a given behaviour are defined as a part of the definition
          of the
          behaviour itself, as further discussed in section
          <ptr target="#TDPMDEF"/>
          below.
        </p>
        <p>
          As a further example, the TEI
          <gi>choice</gi>
          element requires a different behaviour for which the
          name
          <ident>alternate</ident>
          is proposed as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-kh"
            source="#UND">
            <elementSpec
              ident="choice"
              mode="change">
              <model
                behaviour="alternate"
                predicate="sic and corr">
                <param
                  name="default"
                  value="corr"/>
                <param
                  name="alternate"
                  value="sic"/>
              </model>
            </elementSpec>
          </egXML>
          The processing model shown here will be selected for processing a
          <gi>choice</gi>
          element which has both
          <gi>sic</gi>
          and
          <gi>corr</gi>
          child elements.
          The names
          <ident>default</ident>
          and
          <ident>alternate</ident>
          here are provided for convenience.
          The
          <ident>default</ident>
          parameter provides the value of the child
          <gi>corr</gi>
          element, and the
          <ident>alternate</ident>
          parameter will provide that of the child
          <gi>sic</gi>
          elements. If neither
          <gi>param</gi>
          element was supplied, both elements would
            still be available to an application, but the application would need to distinguish them
          for itself.
        </p>
        <p>
          A
          <gi>choice</gi>
          element might contain multiple corrections, each with differing values for their
          <att>cert</att>
          attribute. In the following processing model, we will accept as value of the
          <ident>default</ident>
          attribute only
            those child
          <gi>corr</gi>
          elements which have a value
          <val>high</val>
          for that attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-db"
            source="#UND">
            <elementSpec
              ident="choice"
              mode="change">
              <model
                behaviour="alternate"
                predicate="sic and corr">
                <param
                  name="default"
                  value="corr[@cert='high']"/>
                <param
                  name="alternate"
                  value="sic"/>
              </model>
            </elementSpec>
          </egXML>
        </p>
        <p>
          A
          <gi>choice</gi>
          element might contain several different pairs of alternate elements (
          <gi>abbr</gi>
          and
          <gi>expan</gi>
          ,
          <gi>orig</gi>
          and
          <gi>reg</gi>
          , etc.) We might wish to group together a set of
          processing models for these, for example to determine which of the possible alternatives
          is
          displayed by default whenever a
          <gi>choice</gi>
          element is processed for output to the web:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-it"
            source="#UND">
            <elementSpec
              ident="choice"
              mode="change">
              <modelGrp output="web">
                <model
                  behaviour="alternate"
                  predicate="sic and corr">
                  <param
                    name="default"
                    value="corr[@cert='high']"/>
                  <param
                    name="alternate"
                    value="sic"/>
                </model>
                <model
                  behaviour="alternate"
                  predicate="abbr and expan">
                  <param
                    name="default"
                    value="expan[1]"/>
                  <param
                    name="alternate"
                    value="abbr"/>
                </model>
                <model
                  behaviour="alternate"
                  predicate="orig and reg">
                  <param
                    name="default"
                    value="reg"/>
                  <param
                    name="alternate"
                    value="orig"/>
                </model>
              </modelGrp>
            </elementSpec>
          </egXML>
        </p>
        <p>
          If nothing matches the XPath defining the value of a particular parameter (e.g. if in the
          above
          example there is no correction with
          <att>cert</att>
          =
          <val>high</val>
          ) then the
          <ident>default</ident>
          parameter has no value. It is left to implementors to determine how null-valued parameters
          should be
          processed.
        </p>
      </div>
      <div
        xml:id="TDPMOU"
        type="div3">
        <head>Outputs</head>
        <p>
          As noted above, the
          <att>output</att>
          attribute is used to associate particular processing models
          with a specific type of output. The following example documents a range of processing
          intentions for
          the
          <gi>date</gi>
          element, intended to cope with at least the following three situations:
        </p>
        <list rend="numbered">
          <item>there is text inside the element, and the output is print;</item>
          <item>
            there is no text inside the element but there is a
            <att>when</att>
            attribute, and the output
            is print;
          </item>
          <item>
            there is a
            <att>when</att>
            attribute, there is text inside the element, and the output is
            web
          </item>
        </list>
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDPMOU-egXML-pf"
          source="#UND">
          <elementSpec
            ident="date"
            mode="change">
            <modelGrp output="print">
              <model
                behaviour="inline"
                predicate="text()"/>
              <model
                behaviour="inline"
                predicate="@when and not(text())">
                <param
                  name="content"
                  value="@when"/>
              </model>
            </modelGrp>
            <model
              behaviour="alternate"
              output="web"
              predicate="@when">
              <param
                name="default"
                value="."/>
              <param
                name="alternate"
                value="@when"/>
            </model>
          </elementSpec>
        </egXML>
        <p>
          For output to print we supply two processing models, one for the simplest case where the
          content of
          the
          <gi>date</gi>
          is to be treated as an inline element, and the other for the case where there is
          no content and the value of the
          <att>when</att>
          attribute is to be used in its place. This is
          specified by a parameter, called
          <ident>content</ident>
          in this example. For output to web, we use
          the
          <ident>alternate</ident>
          behaviour discussed in the previous section to indicate that by default
          the content of the element will be used, while retaining access to the value of the
          <att>when</att>
          attribute, this time via a parameter called
          <ident>alternate</ident>
          .
        </p>
      </div>
      <div xml:id="TDPMMS">
        <head>Model sequence</head>
        <p>
          As well as being combined to form model groups, several models may be combined to form a
          <term>model sequence</term>
          . All of the individual components of a model sequence are understood
          to be applied, rather than considered to be mutually exclusive alternatives. For
          example, we might
          wish to define two different behaviours for a
          <gi>note</gi>
          element: the inline behaviour should be
          used to display the value of the note number (given by its
          <att>n</att>
          attribute), while a
          different behaviour (here called
          <ident>footnote</ident>
          ) should be used to display the content of
          the element at a specified place, given by the parameter
          <ident>place</ident>
          . Because both of these
          actions are required, the two models are grouped by a
          <gi>modelSequence</gi>
          element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMS-egXML-ym"
            source="#UND">
            <elementSpec
              ident="note"
              mode="change">
              <modelSequence output="print">
                <model behaviour="inline">
                  <param
                    name="content"
                    value="@n"/>
                </model>
                <model behaviour="footnote">
                  <param
                    name="place"
                    value="'foot'"/>
                </model>
              </modelSequence>
            </elementSpec>
          </egXML>
        </p>
        <p>
          The value of the parameter called
          <ident>place</ident>
          above is an XPath expression supplying an
          arbitrary string (
          <q>foot</q>
          ), which is therefore quoted. It is left to implementors to validate or
          constrain the possible values for such expressions.
        </p>
      </div>
      <!-- another example would be nice -->
      <div xml:id="TDPMDEF">
        <head>Defining a processing model</head>
        <p>
          The processing model for an element is defined using some combination of
          <gi>model</gi>
          ,
          <gi>modelSequence</gi>
          , or
          <gi>modelGrp</gi>
          elements within the
          <gi>elementSpec</gi>
          element containing its specification.
          The processing to be carried out is defined by means of the behaviour specified for each
          <gi>model</gi>
          element, possibly supplying specified values for a number of named parameters. The
          parameters available for a given behaviour are specified using a number of
          <gi>param</gi>
          elements
          grouped together in a
          <gi>paramList</gi>
          element. This
          <gi>paramList</gi>
          is supplied within the
          <gi>valItem</gi>
          used to document and name the behaviour. Here for example is the
          <gi>valItem</gi>
          which defines the
          <ident>link</ident>
          behaviour presented above:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-jc">
            <valItem ident="link">
              <desc>create a hyperlink</desc>
              <paramList>
                <paramSpec ident="content">
                  <desc>supplies the location of some content describing the link</desc>
                </paramSpec>
                <paramSpec ident="uri">
                  <desc>supplies the location of the intended hyperlink</desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>
          Similarly the
          <gi>valItem</gi>
          which defines the behaviour named
          <ident>alternate</ident>
          includes specifications for two
          parameters: one also called
          <ident>alternate</ident>
          and the other called
          <ident>default</ident>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-uc">
            <valItem ident="alternate">
              <desc
                xml:lang="en"
                versionDate="2015-08-21">
                support display of alternative visualisations, for
                example by displaying the preferred content, by displaying both in parallel, or by
                toggling
                between the two.
              </desc>
              <paramList>
                <paramSpec ident="default">
                  <desc
                    xml:lang="en"
                    versionDate="2015-08-21">
                    supplies the location of the preferred
                    content
                  </desc>
                </paramSpec>
                <paramSpec ident="alternate">
                  <desc
                    xml:lang="en"
                    versionDate="2015-08-21">
                    supplies the location of the alternative
                    content
                  </desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>
          The suggested behaviours provided by the
          <gi>model</gi>
          element are informally defined using
          commonly understood terminology, but specific details of how they should be implemented
          are left to
          the implementor. Such decisions may vary greatly depending on the kind of processing
          environment,
          the kind of output envisaged, etc. The intention is to reduce as far as possible any
          requirement for
          the implementor to be aware of TEI-specific rules, and to maximize the ability of the ODD
          to express
          processing intentions without fully specifying an implementation.
        </p>
      </div>
      <div
        xml:id="TDPMIP"
        type="div3">
        <head>Implementation of Processing Models</head>
        <p>
          As elsewhere in these Guidelines, the recommendations of this section are intended to be
          implementation-agnostic, not favouring any particular implementation method or
          technology. An
          implementor may choose, for example, whether to pre-process processing model
          specifications into a
          free standing
          <soCalled>pipeline</soCalled>
          , or to extract and process them dynamically during
          document processing. However, although implementors are generally free to interpret the
          processing
          model documentation according to their own requirements, some general assumptions underlie
          the
          recommendations made here:
          <list>
            <item>
              If a
              <gi>model</gi>
              element has no child
              <gi>param</gi>
              elements, the action specified by
              its behaviour should be applied to the whole element node concerned, including its
              child nodes
              of whatever type. If that behaviour requires distinguishing particular parts of the
              input, an
              implementation may choose either to make those distinctions itself, or to raise an
              error.
            </item>
            <item>
              If a
              <gi>model</gi>
              element has no
              <att>predicate</att>
              or
              <att>output</att>
              attribute then
              it is assumed to apply to all instances of the element defined in its parent
              <gi>elementSpec</gi>
              for all outputs. Otherwise its applicability depends on these
              attributes.
            </item>
            <item>
              Only one of the
              <gi>model</gi>
              s is to be applied for a particular instance of the element, except when they appear
              within a
              <gi>modelSequence</gi>
            </item>
            <item>
              A
              <soCalled>matching</soCalled>
              model is one where the element to be processed satisfies the XPath in the
              <att>predicate</att>
              attribute of the
              <gi>model</gi>
              or
              <gi>modelSequence</gi>
              and the current 
              output method matches the method specified in the
              <att>output</att>
              attribute of the
              <gi>model</gi>
              ,
              <gi>modelSequence</gi>
              , or a containing
              <gi>modelGrp</gi>
              . A
              <gi>model</gi>
              or
              <gi>modelSequence</gi>
              without a
              <att>predicate</att>
              always matches the element to be processed. A
              <gi>model</gi>
              ,
              <gi>modelGrp</gi>
              , or
              <gi>modelSequence</gi>
              without an
              <att>output</att>
              attribute matches any output method.
            </item>
            <item>
              Processing Model implementations must execute only the first matching
              <gi>model</gi>
              or
              <gi>modelSequence</gi>
              in document order.
            </item>
            <item>
              If there are two or more
              <gi>model</gi>
              elements provided for an
              <gi>elementSpec</gi>
              but
              they have different
              <att>output</att>
              attributes then the implementation should choose the
              <gi>model</gi>
              appropriate to the desired output.
            </item>
            <item>
              If there are two or more
              <gi>model</gi>
              elements provided for an
              <gi>elementSpec</gi>
              but
              they have different
              <att>predicate</att>
              attributes then the implementation should choose the
              <gi>model</gi>
              whose
              <att>predicate</att>
              provides the most specific context (where
              <term>specific</term>
              is understood in the same way as in XSLT)
              <!-- need reference -->
            </item>
          </list>
          In the following example, which shows part of the element specification for the
          <gi>head</gi>
          element, there are two
          <gi>model</gi>
          elements, one with and one without a
          <att>predicate</att>
          attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMIP-egXML-yn">
            <model
              behaviour="inline"
              predicate="parent::list">
              <desc
                xml:lang="en"
                versionDate="2015-03-02">
                Model for list headings
              </desc>
              <!-- ... -->
            </model>
            <model behaviour="heading">
              <desc
                xml:lang="en"
                versionDate="2016-03-02">
                Default model for all headings.
              </desc>
              <!-- ... -->
            </model>
          </egXML>
          In this example, an implementation should use the first processing model only for
          <gi>head</gi>
          elements with a
          <gi>list</gi>
          element as parent; for all other
          <gi>head</gi>
          elements, the second
          processing model should be used.
        </p>
        <!--<p> Where the models are only distinguished by the <att>output</att> attribute, then the
          taret form of output should determine which <gi>model</gi> element is applicable. In the
          case of truly ambiguous rules, the implemntation is left to decide how to process these.
          To be clear, two <gi>model</gi> elements inside an <gi>elementSpec</gi> for the
            <gi>head</gi> element with no distinguishing <att>output</att> or <att>predicate</att>
          attributes are not necessarily an error, though an implementation may decide to treat it
          as such.</p>
        <p>This lightly specified implementation model should be interpreted as broadly similar to
          the processing model for XSLT.</p>
-->
        <!-- deleted the foregoing since it repeats points already made-->
        <specGrp
          xml:id="TDSG6"
          n="Elements for documenting processing models">
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/model.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelSequence.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelGrp.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/outputRendition.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramList.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramSpec.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/param.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/att.predicate.xml"/>
        </specGrp>
      </div>
    </div>
  </div>
  <div
    xml:id="TDCLA"
    type="div3">
    <head>Class Specifications</head>
    <p>
      The element
      <gi>classSpec</gi>
      is used to document either an
      <term>attribute class</term>
      or a
      <soCalled>model class</soCalled>
      , as defined in section
      <ptr target="#STEC"/>
      . A corresponding
      <gi>classRef</gi>
      element may be used to select a specific named class from those available.
      <specList>
        <specDesc
          atts="type "
          key="classSpec"/>
        <specDesc
          atts="expand"
          key="classRef"/>
        <specDesc
          atts="org"
          key="attList"/>
      </specList>
    </p>
    <p>
      A model class specification does not list all of its members. Instead, its members declare
      that they
      belong to it by means of a
      <gi>classes</gi>
      element contained within the relevant
      <gi>elementSpec</gi>
      .
      This will contain a
      <gi>memberOf</gi>
      element for each class of which the relevant element is a member,
      supplying the name of the relevant class. For example, the
      <gi>elementSpec</gi>
      for the element
      <gi>hi</gi>
      contains the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cb"
        xml:lang="und"
        source="#UND">
        <classes>
          <memberOf key="model.hiLike"/>
        </classes>
      </egXML>
      This indicates that the
      <gi>hi</gi>
      element is a member of the class with identifier
      <ident type="class">model.hiLike</ident>
      . The
      <gi>classSpec</gi>
      element that documents this class contains
      the following declarations:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-sy">
        <classSpec
          ident="model.hiLike"
          type="model">
          <desc>
            groups phrase-level elements related to highlighting that have no specific semantics
          </desc>
          <classes>
            <memberOf key="model.highlighted"/>
          </classes>
        </classSpec>
      </egXML>
      which indicate that the class
      <ident type="class">model.hiLike</ident>
      is actually a member (or
      subclass) of the class
      <ident type="class">model.highlighted</ident>
      .
    </p>
    <p>
      The function of a model class declaration is to provide another way of referring to a group of
      elements. It does not confer any other properties on the elements which constitute its
      membership.
    </p>
    <p>
      The attribute
      <att>type</att>
      is used to distinguish between
      <soCalled>model</soCalled>
      and
      <soCalled>attribute</soCalled>
      classes. In the case of attribute classes, the attributes provided by
      membership in the class are documented by an
      <gi>attList</gi>
      element contained within the
      <gi>classSpec</gi>
      . In the case of model classes, no further information is needed to define the class
      beyond its description, its identifier, and optionally any classes of which it is a member.
    </p>
    <p>
      When a model class is referenced in the content model of an element (i.e. by means of a
      <gi>classRef</gi>
      element within the
      <gi>content</gi>
      of an
      <gi>elementSpec</gi>
      ), its meaning will
      depend on the value of its
      <att>expand</att>
      attribute.
    </p>
    <p>
      If this attribute is not specified, the
      <gi>classRef</gi>
      is interpreted to mean an alternated list of
      all the current members of the class named. For example, suppose that the members of the class
      <ident type="class">model.hiLike</ident>
      are elements
      <gi>hi</gi>
      ,
      <gi scheme="imaginary">it</gi>
      , and
      <gi scheme="imaginary">bo</gi>
      . Then a content model such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cr"
        xml:lang="und"
        source="#UND">
        <content>
          <classRef key="model.hiLike"/>
        </content>
      </egXML>
      would be equivalent to the explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-bz"
        xml:lang="und"
        source="#UND">
        <content>
          <alternate>
            <elementRef key="hi"/>
            <elementRef key="it"/>
            <elementRef key="bo"/>
          </alternate>
        </content>
      </egXML>
      (or, to use RELAX NG compact syntax,
      <code>( hi | it | bo )</code>
      ).
      However, a content model of
      <code><![CDATA[<classRef
      expand="sequence"/>]]></code>
      would be equivalent to the
      following explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-zi"
        xml:lang="und"
        source="#UND">
        <content>
          <sequence>
            <elementRef key="hi"/>
            <elementRef key="it"/>
            <elementRef key="bo"/>
          </sequence>
        </content>
      </egXML>
      (or, in RELAX NG compact syntax,
      <code>( hi, it, bo )</code>
      ).
    </p>
    <!-- <p>The following suffixes, appended with an underscore, can be given to a class name when it is referenced in a
        content model: <list type="gloss">
          <label>alternation</label>
          <item>members of the class are alternatives</item>
          <label>sequence</label>
          <item>members of the class are to be provided in sequence</item>
          <label>sequenceOptional</label>
          <item>members of the class may be provided, in sequence, but are optional</item>
          <label>sequenceOptionalRepeatable</label>
          <item>members of the class may be provided one or more times, in sequence, but are optional</item>
          <label>sequenceRepeatable</label>
          <item>members of the class must be provided one or more times, in sequence</item>
        </list>
      </p>
      <p>Thus a reference to <ident type="class">model.hiLike_sequenceOptional</ident> in a content model would be
        equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:optional>
              <rng:ref name="hi"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="it"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="bo"/>
            </rng:optional>
          </rng:zeroOrMore></egXML> A reference to <ident type="class">model.hiLike_sequenceRepeatable</ident> would
        however be equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:oneOrMore>
              <rng:ref name="hi"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="it"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="bo"/>
            </rng:oneOrMore>
          </rng:zeroOrMore></egXML> and a reference to <ident type="class"
          >model.hiLike_sequenceOptionalRepeatable</ident> would be equivalent to: <egXML xml:lang="und"
          xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:zeroOrMore>
              <rng:ref name="hi"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="it"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="bo"/>
            </rng:zeroOrMore>
          </rng:zeroOrMore></egXML></p>
      <p>The <soCalled>sequence</soCalled> in which members of a class appear in a content model when one of the
        sequence options is used is that in which the elements are declared.</p>
      <p>In principle, all these possibilities are available to any element making reference to any class. The
          <gi>classSpec</gi> element defining the class may however limit the possibilities by means of its
          <att>generate</att> attribute, which can be used to say that this particular model may only be referenced in a
        content model with the suffixes it specifies. For example, if the <gi>classSpec</gi> for <ident type="class"
          >model.hiLike</ident> took the form <tag>classSpec ident="model.hiLike" generate="sequence
          sequenceOptional"</tag> then a content model referring to (say) <ident type="class"
          >model.hiLike_sequenceRepeatable</ident> would be regarded as invalid by an ODD processor.</p>-->
    <p>
      An attribute class (a
      <gi>classSpec</gi>
      of
      <att>type</att>
      <val>atts</val>
      ) contains an
      <gi>attList</gi>
      element which lists the attributes that all the members of
      that class inherit from it. For example, the class
      <ident type="class">att.interpLike</ident>
      defines a
      small set of attributes common to all elements which are members of that class: those
      attributes are
      listed by the
      <gi>attList</gi>
      element contained by the
      <gi>classSpec</gi>
      for
      <ident type="class">att.interpLike</ident>
      . When processing the documentation elements for elements which are members of
      that class, an ODD processor is required to extend the
      <gi>attList</gi>
      (or equivalent) for such
      elements to include any attributes defined by the
      <gi>classSpec</gi>
      elements concerned. There is a
      single global attribute class,
      <ident type="class">att.global</ident>
      , to which some modules contribute
      additional attributes when they are included in a schema.
    </p>
    <specGrp
      xml:id="TDSG5"
      n="Element specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/content.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/att.repeatable.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/model.contentPart.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/sequence.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/alternate.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/interleave.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintDecl.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraint.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attList.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attDef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/datatype.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataFacet.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/defaultVal.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valDesc.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valItem.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valList.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/textNode.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/anyElement.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/empty.xml"/>
    </specGrp>
  </div>
  <div
    xml:id="TDENT"
    type="div3">
    <head>Macro Specifications</head>
    <p>
      The
      <gi>macroSpec</gi>
      element is used to declare and document predefined strings or patterns not
      otherwise documented by the elements described in this section. A corresponding
      <gi>macroRef</gi>
      element may be used to select a specific named pattern from those available. Patterns are used
      as a
      shorthand chiefly to describe common content models and datatypes, but may be used for any
      purpose. The
      following elements are used to represent patterns:
      <specList>
        <specDesc key="macroSpec"/>
        <specDesc
          atts="key"
          key="macroRef"/>
      </specList>
    </p>
  </div>
  <div xml:id="TDB1">
    <head>Building a TEI Schema</head>
    <!-- this lot doesnt belong here -->
    <p>
      The specification elements, and some of their children, are all members of the
      <ident type="class">att.identified</ident>
      class, from which they inherit the following attributes:
      <specList>
        <specDesc
          atts="ident predeclare module"
          key="att.identified"/>
      </specList>
      This attribute class is a subclass of the
      <ident type="class">att.combinable</ident>
      class
      from which it (and some other elements) inherits the following attribute:
      <specList>
        <specDesc
          atts="mode"
          key="att.combinable"/>
      </specList>
      This attribute class, in turn, is a subclass of the
      <ident type="class">att.deprecated</ident>
      class, from which it inherits the following attribute:
      <specList>
        <specDesc
          atts="validUntil"
          key="att.deprecated"/>
      </specList>
      The
      <att>validUntil</att>
      attribute may be used to signal an intent to remove a construct
      from future versions of the schema being specified.
    </p>
    <xi:include href="../../Specs/att.combinable.xml"/>
    <xi:include href="../../Specs/att.identified.xml"/>
    <xi:include href="../../Specs/att.deprecated.xml"/>
    <p>
      The
      <gi>elementSpec</gi>
      ,
      <gi>attDef</gi>
      and
      <gi>schemaSpec</gi>
      specification elements also have an
      attribute which determines which namespace to which the object being created will belong. In
      the case of
      <gi>schemaSpec</gi>
      , this namespace is inherited by all the elements created in the schema, unless
      they have their own
      <att>ns</att>
      .
      <specList>
        <specDesc key="att.namespaceable"/>
      </specList>
    </p>
    <xi:include href="../../Specs/att.namespaceable.xml"/>
    <p>
      These attributes are used by an ODD processor to determine how declarations are to be combined
      to form
      a schema or DTD, as further discussed in this section.
    </p>
    <!-- end of this lot -->
    <div xml:id="TDbuild">
      <head>TEI customizations</head>
      <p>
        As noted above, a TEI schema is defined by a
        <gi>schemaSpec</gi>
        element containing an arbitrary
        mixture of explicit declarations for objects (i.e. elements, classes, patterns, or macro
        specifications) and references to other objects containing such
        declarations (i.e. references to
        specification groups, or to modules). A major purpose of this mechanism is to simplify the
        process of
        defining user customizations, by providing a formal method for the user to combine new
        declarations
        with existing ones, or to modify particular parts of existing declarations.
      </p>
      <p>
        In the simplest case, a user-defined schema might just combine all the declarations from two
        nominated modules:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-kf"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="core"/>
            <moduleRef key="linking"/>
          </schemaSpec>
        </egXML>
        An ODD processor, given such a document, should combine the declarations which belong to the
        named
        modules, and deliver the result as a schema of the requested type. It may also generate
        documentation
        for the elements declared by those modules. No source is specified for the modules, and the
        schema
        will therefore combine the declarations found in the most recent release version of the TEI
        Guidelines
        known to the ODD processor in use.
      </p>
      <p>
        The value specified for the
        <att>source</att>
        attribute, when it is supplied as a URL, specifies any
        convenient location from which the relevant ODD files may be obtained. For the current
        release of the
        TEI Guidelines, a URL in the form
        <code>http://www.tei-c.org/Vault/P5/x.y.z/xml/tei/odd/p5subset.xml</code>
        may be used, where
        <code>x.y.z</code>
        represents the P5 version number, e.g.
        <code>1.3.0</code>
        . Alternatively, if the
        ODD files are locally installed, it may be more convenient to supply a value such as
        <val>../ODDs/p5subset.xml"</val>
        .
        <!--Returning to the above example, 
<egXML xml:lang="und"
       xmlns="http://www.tei-c.org/ns/Examples"><schemaSpec
                                                    ident="example" source="http://www.tei-c.org/release/xml/tei/odd/Source/Guidelines/fr/guidelines-en.xml">
<moduleRef key="core"/>
<moduleRef key="linking"/>
</schemaSpec></egXML>
would have a similar effect, except that the French language source for the
most recent version of the Guidelines would be used instead.-->
      </p>
      <p>
        The value for the
        <att>source</att>
        attribute may be any form of URI. A set of TEI-conformant
        specifications in a form directly usable by an ODD processor must be available at the
        location
        indicated. When no
        <att>source</att>
        value is supplied, an ODD processor may either raise an error or
        assume that the location of the current release of the TEI Guidelines is intended.
      </p>
      <p>
        If the source is specified in the form of a private URI, the form recommended is
        <code>aaa:x.y.z</code>
        , where
        <code>aaa</code>
        is a prefix indicating the markup language in use,
        and
        <code>x.y.z</code>
        indicates the version number. For example,
        <code>tei:1.2.1</code>
        should be
        used to reference release 1.2.1 of the current TEI Guidelines. When such a URI is used, it
        will
        usually be necessary to translate it before such a file can be used in blind interchange.
      </p>
      <p>
        The effect of a
        <gi>moduleRef</gi>
        element is to include in the schema all declarations provided by
        that module. This may be modified by means of the attributes
        <att>include</att>
        and
        <att>except</att>
        which allow the encoder to supply an explicit lists of elements from the stated module which
        are to be
        included or excluded respectively. For example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-zo"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef
              except="add del orig reg"
              key="core"/>
            <moduleRef
              include="linkGrp link"
              key="linking"/>
          </schemaSpec>
        </egXML>
        The schema specified here will include all the elements supplied by the core module except
        for
        <gi>add</gi>
        ,
        <gi>del</gi>
        ,
        <gi>orig</gi>
        , and
        <gi>reg</gi>
        . It will also include only the
        <gi>linkGrp</gi>
        and
        <gi>link</gi>
        elements from the linking module.
      </p>
      <p>
        Alternatively, the element
        <gi>elementRef</gi>
        may be used to indicate explicitly which elements are
        to be included in a schema. The same effect as the preceding example might thus be achieved
        by the
        following:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ww"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef
              except="add del orig reg"
              key="core"/>
            <elementRef key="linkGrp"/>
            <elementRef key="link"/>
          </schemaSpec>
        </egXML>
        Note that in this last case, there is no need to specify the name of the module from which
        the two
        element declarations are to be found; in the TEI scheme, element names are unique across all
        modules.
        The module is simply a convenient way of grouping together a number of related declarations.
      </p>
      <p>
        In the same way, a schema may select a subset of the attributes available in a specific
        class, 
      using the
        <gi>classRef</gi>
        element to point to an attribute class:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-oq"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="tei"/>
            <!-- ... -->
            <classRef
              include="corresp"
              key="att.global.linking"/>
            <!-- ... -->
          </schemaSpec>
        </egXML>
        Here, only the
        <att>corresp</att>
        attribute is included; the other attributes in the class
        are not available. The same effect can be achieved using
        <att>except</att>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-om"
          xml:lang="en"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="tei"/>
            <!-- ... -->
            <classRef
              except="copyOf exclude next prev sameAs select synch"
              key="att.global.linking"/>
            <!-- ... -->
          </schemaSpec>
        </egXML>
      </p>
      <p>
        A schema may also include declarations for new elements, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ys"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="header"/>
            <moduleRef key="verse"/>
            <elementSpec ident="soundClip">
              <classes>
                <memberOf key="model.pPart.data"/>
              </classes>
            </elementSpec>
          </schemaSpec>
        </egXML>
        A declaration for the element
        <gi scheme="imaginary">soundClip</gi>
        , which is not defined in the TEI
        scheme, will be added to the output schema. This element will also be added to the existing
        TEI class
        <ident type="class">model.pPart.data</ident>
        , and will thus be available in TEI conformant
        documents. Attributes from existing TEI classes could be added to the new element using
        <gi>attRef</gi>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-de"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="header"/>
            <moduleRef key="verse"/>
            <elementSpec ident="soundClip">
              <classes>
                <memberOf key="model.pPart.data"/>
              </classes>
              <attList>
                <attRef
                  class="att.global.source"
                  key="source"/>
              </attList>
            </elementSpec>
          </schemaSpec>
        </egXML>
        This will provide the
        <att>source</att>
        attribute from the
        <ident type="class">att.global.source</ident>
        class on the new
        <gi scheme="imaginary">soundClip</gi>
        element.
      </p>
      <p>
        A schema might also include re-declarations of existing elements, as in the following
        example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-wi"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="header"/>
            <moduleRef key="teistructure"/>
            <elementSpec
              ident="head"
              mode="change">
              <content>
                <macroRef key="macro.xtext"/>
              </content>
            </elementSpec>
          </schemaSpec>
        </egXML>
        The effect of this is to redefine the content model for the element
        <gi>head</gi>
        as plain text, by
        over-riding the
        <gi>content</gi>
        child of the selected
        <gi>elementSpec</gi>
        . The attribute
        specification
        <code>mode="change"</code>
        has the effect of over-riding only those children elements of
        the
        <gi>elementSpec</gi>
        which appear both in the original specification and in the new specification
        supplied above:
        <gi>content</gi>
        in this example. Note that if the value for
        <att>mode</att>
        were
        <val>replace</val>
        , the effect would be to replace all children elements of the original
        specification with the children elements of the new specification, and thus (in this
        example) to
        delete all of them except
        <gi>content</gi>
        .
      </p>
      <p>
        A schema may not contain more than two declarations for any given component. The value of
        the
        <att>mode</att>
        attribute is used to determine exactly how the second declaration (and its
        constituents) should be combined with the first. The following table summarizes how a
        processor should
        resolve duplicate declarations; the term
        <term>identifiable</term>
        refers to those elements which can
        have a
        <att>mode</att>
        attribute:
        <table xml:id="TDbuild-table-ue">
          <row role="label">
            <cell>mode value</cell>
            <cell>existing declaration</cell>
            <cell>effect</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>no</cell>
            <cell>add new declaration to schema; process its children in add mode</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>yes</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>yes</cell>
            <cell>
              retain existing declaration; process new children in replace mode; ignore existing
              children
            </cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>yes</cell>
            <cell>
              process identifiable children according to their modes; process unidentifiable
              children in
              replace mode; retain existing children where no replacement or change is provided
            </cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>yes</cell>
            <cell>ignore existing declaration and its children</cell>
          </row>
        </table>
      </p>
    </div>
    <div
      xml:id="ST-aliens"
      type="div3">
      <head>Combining TEI and Non-TEI Modules</head>
      <p>
        In the simplest case, all that is needed to include a non-TEI module in a schema is to
        reference its
        RELAX NG source using the
        <att>url</att>
        attribute on
        <gi>moduleRef</gi>
        . The following specification,
        for example, creates a schema in which declarations from the non-TEI module
        <ident type="file">svg11.rng</ident>
        (defining Standard Vector Graphics) are included. To avoid any risk of name
        clashes, the schema specifies that all TEI patterns generated should be prefixed by the
        string "TEI_".
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-oe"
          xml:lang="und"
          source="#UND">
          <schemaSpec
            ident="testsvg"
            prefix="TEI_"
            start="TEI svg">
            <moduleRef key="header"/>
            <moduleRef key="core"/>
            <moduleRef key="tei"/>
            <moduleRef key="textstructure"/>
            <moduleRef url="svg11.rng"/>
          </schemaSpec>
        </egXML>
      </p>
      <p>
        This specification generates a single schema which might be used to validate either a TEI
        document
        (with the root element
        <gi>TEI</gi>
        ), or an SVG document (with a root element
        <gi>svg:svg</gi>
        ), but
        would
        <emph>not</emph>
        validate a TEI document containing
        <gi>svg:svg</gi>
        or other elements from the
        SVG language. For that to be possible, the
        <gi>svg:svg</gi>
        element must become a member of a TEI
        model class (
        <ptr target="#STEC"/>
        ), so that it may be referenced by other TEI elements. To achieve
        this, we modify the last
        <gi>moduleRef</gi>
        in the above example as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-bm"
          xml:lang="und"
          source="#UND">
          <moduleRef url="svg11.rng">
            <content>
              <rng:define
                combine="choice"
                name="TEI_model.graphicLike">
                <rng:ref name="svg"/>
              </rng:define>
            </content>
          </moduleRef>
        </egXML>
      </p>
      <p>
        This states that when the declarations from the
        <ident type="file">svg11.rng</ident>
        module are
        combined with those from the other modules, the declaration for the model class
        <ident type="class">model.graphicLike</ident>
        in the TEI module should be extended to include the element
        <gi>svg:svg</gi>
        as an alternative. This has the effect that elements in the TEI scheme which define
        their content model in terms of that element class (notably
        <gi>figure</gi>
        ) can now include it. A
        RELAX NG schema generated from such a specification can be used to validate documents in
        which the TEI
        <gi>figure</gi>
        element contains any valid SVG representation of a graphic, embedded within an
        <gi>svg:svg</gi>
        element.
      </p>
      <!-- add something on @base attribute ? -->
    </div>
    <div
      xml:id="TD-LinkingSchemas"
      type="div2">
      <head>Linking Schemas to XML Documents</head>
      <p>
        Schemas can be linked to XML documents by means of the
        <tag type="pi">?xml-model?</tag>
        processing
        instruction described in the W3C Working Group Note
        <title level="m">
          Associating Schemas with XML
          documents
        </title>
        (
        <ptr target="https://www.w3.org/TR/xml-model/"/>
        ).
        <tag type="pi">?xml-model?</tag>
        can be used for any type of schema, and may be used for multiple schemas:
        <eg xml:space="preserve"><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
<?xml-model href="checkLinks.sch" type="application/xml" schematypens="http://purl.oclc.org/dsdl/schematron" ?>
<?xml-model href="tei_tite.odd" type="application/tei+xml" schematypens="http://www.tei-c.org/ns/1.0" ?>]]></eg>
        This example includes a standard RELAX NG schema, a Schematron schema which might be used
        for checking
        that all pointing attributes point at existing targets, and also a link to the TEI ODD file
        from which
        the RELAX NG schema was generated. See also
        <ptr target="#HDSCHSPEC"/>
        for details of another method
        of linking an ODD specification into your file by including a
        <gi>schemaSpec</gi>
        element in
        <gi>encodingDesc</gi>
        .
      </p>
    </div>
  </div>
  <div
    xml:id="TDformal"
    type="div2">
    <head>Module for Documentation Elements</head>
    <p>
      The module described in this chapter makes available the following components:
      <moduleSpec
        xml:id="DTDDTD"
        ident="tagdocs">
        <idno type="FPI">Documentation Elements</idno>
        <desc
          xml:lang="en"
          versionDate="2019-07-07">
          Documentation of TEI and other XML markup languages
        </desc>
        <desc
          xml:lang="fr"
          versionDate="2018-07-12">
          Éléments de déclaration d’un modèle
        </desc>
        <desc
          xml:lang="zh-TW"
          versionDate="2018-07-12">
          TEI模組說明
        </desc>
        <desc
          xml:lang="it"
          versionDate="2018-07-12">
          Documentazione dei moduli TEI
        </desc>
        <desc
          xml:lang="pt"
          versionDate="2018-07-12">
          Documentação dos módulos TEI
        </desc>
        <desc
          xml:lang="ja"
          versionDate="2018-07-12">
          タグ定義モジュール
        </desc>
      </moduleSpec>
      The selection and combination of modules to form a TEI schema is
    described in
      <ptr target="#STIN"/>
      .
    </p>
    <p>
      The elements described
    in this chapter are all members of one of three classes:
      <ident type="class">model.oddDecl</ident>
      ,
      <ident type="class">model.oddRef</ident>
      , or
      <ident type="class">model.phrase.xml</ident>
      , with the exceptions of
      <gi>schemaSpec</gi>
      (a member of
      <ident type="class">model.divPart</ident>
      ) and both
      <gi>eg</gi>
      and
      <gi>egXML</gi>
      (members of
      <ident type="class">model.common</ident>
      and
      <ident type="class">model.egLike</ident>
      ). All of these classes are
    declared along with the other general TEI classes, in the basic
    structure module documented in
      <ptr target="#ST"/>
      .
    </p>
    <p>
      In addition, some elements are members of the
      <ident type="class">att.identified</ident>
      class, which is documented in
      <ptr target="#TDbuild"/>
      above.
    </p>
    <specGrp>
      <specGrpRef target="#TDSG1"/>
      <specGrpRef target="#TDSG2"/>
      <specGrpRef target="#TDSG3"/>
      <specGrpRef target="#TDSG4"/>
      <specGrpRef target="#TDSG5"/>
    </specGrp>
  </div>
</div>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:rng="http://relaxng.org/ns/structure/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xmlns:xi="http://www.w3.org/2001/XInclude"
  xml:id="TD"
  n="27"
  type="div1">
  <head>Documentation Elements</head>
  <p>
    This chapter describes a module which may be used for the documentation of the XML elements and
    element
    classes which make up any markup scheme, in particular that described by the TEI Guidelines, and
    also for
    the automatic generation of schemas or DTDs conforming to that documentation. It should be used
    also by
    those wishing to customize or modify these Guidelines in a conformant manner, as further
    described in
    chapters
    <ptr target="#MD"/>
    and
    <ptr target="#CF"/>
    and may also be useful in the documentation of any
    other comparable encoding scheme, even though it contains some aspects which are specific to the
    TEI and
    may not be generally applicable.
  </p>
  <p>
    An overview of the kind of processing environment envisaged for the module described by this
    chapter may
    be helpful. In the remainder of this chapter we refer to software which provides such a
    processing
    environment as an
    <term>ODD processor</term>
    .
    <note place="bottom">
      ODD is short for
      <q>
        One Document Does it
        all
      </q>
      , and was the name invented by the original TEI Editors for the predecessor of the system
      currently used for this purpose. See further
      <ptr target="#Burnard1995b"/>
      and
      <ptr target="#TD-BIBL-01"/>
      .
    </note>
    Like any other piece of XML software, an ODD processor may be instantiated in many ways: the
    current system uses a number of XSLT stylesheets which are freely available from the TEI, but
    this
    specification makes no particular assumptions about the tools which will be used to provide an
    ODD
    processing environment.
  </p>
  <p>
    As the name suggests, an ODD processor uses a single XML document to generate multiple
    outputs. These
    outputs will include:
    <list rend="bulleted">
      <item>
        formal reference documentation for elements, attributes, element
        classes, patterns, etc. such as
        those provided in
        <ptr target="#REF-ELEMENTS"/>
        below;
      </item>
      <item>
        detailed descriptive documentation, embedding some parts of the formal reference
        documentation,
        such as the tag description lists provided in this and other chapters of these Guidelines;
      </item>
      <item>
        declarative code for one or more XML schema languages, such as RELAX NG, W3C Schema, ISO
        Schematron, or DTD.
      </item>
      <!-- item>declarative code for fragments which can be assembled to make up
an XML Document Type Declaration.</item-->
    </list>
  </p>
  <p>
    The input required to generate these outputs consists of running prose, and special purpose
    elements
    documenting the components (elements, classes, etc.) which are to be declared in the chosen
    schema
    language. All of this input is encoded in XML using elements defined in this chapter. In order
    to support
    more than one schema language, these elements constitute a comparatively high-level model which
    can then
    be mapped by an ODD processor to the specific constructs appropriate for the schema language in
    use.
    Although some modern schema languages such as RELAX NG or W3C Schema natively support
    self-documentary
    features of this kind, we have chosen to retain the ODD model, if only for reasons of
    compatibility with
    earlier versions of these Guidelines. For reasons of backwards compatibility, the ISO standard
    XML schema
    language RELAX NG (
    <ptr target="http://www.relaxng.org"/>
    ) may be used as a means of declaring content
    models and datatypes, but it is also possible to express content models using native TEI XML
    constructs.
    We also use the ISO Schematron language to define additional constraints beyond those expressed
    in the
    content model, as further discussed in
    <ptr target="#TDTAGCONS"/>
    below.
  </p>
  <p>
    In the TEI system, a
    <term>schema</term>
    is built by combining element and attribute declarations, more
    or less as required. Each element is documented by an appropriate
    <term>specification element</term>
    and
    has an identifier unique across the whole TEI scheme. For convenience, these specifications are
    grouped
    into a number of discrete
    <term>modules</term>
    , which can also be combined more or less as required. Each
    major chapter of these Guidelines defines a distinct module. Each module declares a number of
    <term>elements</term>
    specific to that module, and may also populate particular
    <term>classes</term>
    .
    All classes are available globally, irrespective of the module in which they are
    declared; particular
    modules extend the meaning of a class by adding elements or attributes to it. Wherever
    possible, element
    content models are defined in terms of classes rather than in terms of specific
    elements. Modules can also
    declare particular
    <term>patterns</term>
    , which act as short-cuts for commonly used content models or
    class references.
  </p>
  <p>
    In the present chapter, we discuss the components needed to support this system. In
    addition, section
    <ptr target="#TDphrase"/>
    discusses some general purpose elements which may be useful in any kind of
    technical documentation, wherever there is need to talk about technical features of an XML
    encoding such
    as element names and attributes. Section
    <ptr target="#TDmodules"/>
    discusses the elements which are used
    to document XML
    <term>modules</term>
    and their high-level components. Section
    <ptr target="#TDcrystals"/>
    discusses the elements which document XML elements and their attributes, element classes, and
    generic
    patterns or macros. Finally, section
    <ptr target="#TDformal"/>
    provides a summary overview of the elements
    provided by this module.
  </p>
  <div
    xml:id="TDphrase"
    type="div2">
    <head>Phrase Level Documentary Elements</head>
    <div
      xml:id="TDphraseTE"
      type="div3">
      <head>Phrase Level Terms</head>
      <p>
        In any kind of technical documentation, the following phrase-level elements may be found
        useful for
        marking up strings of text which need to be distinguished from the running text because they
        come from
        some formal language:
        <specList>
          <specDesc
            atts="lang"
            key="code"/>
          <specDesc key="ident"/>
        </specList>
        Like other phrase-level elements used to indicate the semantics of a typographically
        distinct string, these are members of the
        <ident type="class">model.emphLike</ident>
        class. They are
        available anywhere that running prose is permitted when the module defined by this chapter
        is included
        in a schema.
      </p>
      <p>
        The
        <gi>code</gi>
        and
        <gi>ident</gi>
        elements are intended for use when citing brief passages in some
        formal language such as a programming language, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-mq"
          source="#UND">
          <p>
            If the variable
            <ident>z</ident>
            has a value of zero, a statement such as
            <code>x=y/z</code>
            will
            usually cause a fatal error.
          </p>
        </egXML>
      </p>
      <p>
        If the cited phrase is a mathematical or chemical formula, the more specific
        <gi>formula</gi>
        element
        defined by the
        <ident type="module">figures</ident>
        module (
        <ptr target="#FTFOR"/>
        ) may be more
        appropriate.
      </p>
      <p>
        A further group of similar phrase-level elements is also defined for the special case of
        representing
        parts of an XML document:
        <specList>
          <specDesc key="att"/>
          <specDesc key="gi"/>
          <specDesc key="tag"/>
          <specDesc key="val"/>
        </specList>
        These elements constitute the
        <ident type="class">model.phrase.xml</ident>
        class, which is
        also a subclass of
        <ident type="class">model.phrase</ident>
        . They are also available anywhere that
        running prose is permitted when the module defined by this chapter is included in a schema.
      </p>
      <p>
        As an example of the recommended use of these elements, we quote from an imaginary TEI
        working paper:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseTE-egXML-ak"
          source="#NONE">
          <p>
            The
            <gi>gi</gi>
            element is used to tag element
            names when they appear in the text; the
            <gi>tag</gi>
            element however is used to show how a tag as
            such might appear. So one might talk of an occurrence of the
            <gi>blort</gi>
            element which had been
            tagged
            <tag>blort type='runcible'</tag>
            . The
            <att>type</att>
            attribute may take any name token as
            value; the default value is
            <val>spqr</val>
            , in memory of its creator.
          </p>
        </egXML>
      </p>
      <p>
        Within technical documentation, it is also often necessary to provide more extended examples
        of usage
        or to present passages of markup for discussion. The following special elements are provided
        for these
        purposes:
        <specList>
          <specDesc key="eg"/>
          <specDesc key="egXML"/>
        </specList>
      </p>
      <p>
        Like the
        <gi>code</gi>
        element, the
        <gi>egXML</gi>
        element is used to mark strings of formal code, or
        passages of XML markup. The
        <gi>eg</gi>
        element may be used to enclose any kind of example, which will
        typically be rendered as a distinct block, possibly using particular formatting
        conventions, when the
        document is processed. It is a specialized form of the more general
        <gi>q</gi>
        element provided by the
        TEI core module. In documents containing examples of XML markup, the
        <gi>egXML</gi>
        element should be
        used for preference, as further discussed below in
        <ptr target="#TDeg"/>
        , since the content of this
        element can be checked for well-formedness.
      </p>
      <p>
        These elements are added to the class
        <ident type="class">model.egLike</ident>
        when this module is
        included in a schema. That class is a part of the general
        <ident type="class">model.inter</ident>
        class, thus permitting
        <gi>eg</gi>
        or
        <gi>egXML</gi>
        elements to appear either within or between
        paragraph-like elements.
      </p>
    </div>
    <div
      xml:id="TDphraseEA"
      type="div3">
      <head>Element and Attribute Descriptions</head>
      <p>
        Within the body of a document using this module, the following elements may be used to
        reference
        parts of the specification elements discussed in section
        <ptr target="#TDcrystals"/>
        , in particular
        the brief prose descriptions these provide for elements and attributes.
        <specList>
          <specDesc key="specList"/>
          <specDesc
            atts="atts"
            key="specDesc"/>
        </specList>
      </p>
      <p>
        TEI practice recommends that a
        <gi>specList</gi>
        listing the elements under discussion introduce each
        subsection of a module's documentation. The source for the present section, for
        example, begins as
        follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDphraseEA-egXML-jl"
          source="#SELF">
          <div>
            <head>Element and Attribute Descriptions</head>
            <p>
              Within the body of a document using this module, the following elements may be used to
              reference parts of the specification elements
discussed in section
              <ptr target="#TDcrystals"/>
              , in particular the brief prose descriptions these provide for elements and
              attributes.
              <specList>
                <specDesc key="specList"/>
                <specDesc
                  atts="atts"
                  key="specDesc"/>
              </specList>
            </p>
            <p>
              TEI practice recommends that a
              <gi>specList</gi>
              listing the elements under …
            </p>
            <!-- ... -->
          </div>
        </egXML>
      </p>
      <p>
        When formatting the
        <gi>ptr</gi>
        element in this example, an ODD processor might simply generate the
        section number and title of the section referred to, perhaps additionally inserting a link
        to the
        section. In a similar way, when processing the
        <gi>specDesc</gi>
        elements, an ODD processor may
        recover relevant details of the elements being specified (
        <gi>specList</gi>
        and
        <gi>specDesc</gi>
        in
        this case) from their associated declaration elements: typically, the details recovered will
        include a
        brief description of the element and its attributes. These, and other data, will be stored
        in a
        specification element elsewhere within the current document, or they may be supplied by the
        ODD
        processor in some other way, for example from a database. For this reason, the link to the
        required
        specification element is always made using a TEI-defined key rather than an XML IDREF
        value. The ODD
        processor uses this key as a means of accessing the specification element required. There is
        no
        requirement that this be performed using the XML ID/IDREF mechanism, but there is an
        assumption that
        the identifier be unique.
      </p>
      <p>
        A
        <gi>specDesc</gi>
        generates in the documentation the identifier, and also the contents of the
        <gi>desc</gi>
        child of whatever specification element is indicated by its
        <att>key</att>
        attribute,
        as in the example above. Documentation for any attributes specified by the
        <att>atts</att>
        attribute
        will also be generated as an associated attribute list.
      </p>
      <specGrp
        xml:id="TDSG1"
        n="Phrase-level elements for tag documentation">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/att.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/code.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/eg.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/egXML.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/gi.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/ident.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/tag.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/val.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specList.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/specDesc.xml"/>
      </specGrp>
    </div>
  </div>
  <div
    xml:id="TDmodules"
    type="div2">
    <head>Modules and Schemas</head>
    <p>
      As mentioned above, the primary purpose of this module is to facilitate the documentation and
      creation
      of an XML schema derived from the TEI Guidelines. The following elements are provided for this
      purpose:
      <specList>
        <specDesc key="schemaSpec"/>
        <specDesc key="moduleSpec"/>
        <specDesc
          atts="include except"
          key="moduleRef"/>
        <specDesc key="specGrp"/>
        <specDesc key="specGrpRef"/>
        <specDesc key="attRef"/>
        <specDesc key="elementRef"/>
      </specList>
      <!-- HIC DESUNT MULTA -->
      A
      <term>module</term>
      is a convenient way of grouping together element and
      other declarations, and of associating an externally-visible name with the resulting group. A
      <term>specification group</term>
      performs essentially the same function, but the resulting group is
      not accessible outside the scope of the ODD document in which it is defined, whereas a module
      can be
      accessed by name from any TEI schema specification. Elements, and their attributes, element
      classes, and
      patterns are all individually documented using further elements described in section
      <ptr target="#TDcrystals"/>
      below; part of that specification includes the name of the module to which the
      component belongs.
    </p>
    <p>
      An ODD processor generating XML DTD or schema fragments from a document marked up according to
      the
      recommendations of this chapter will generate such fragments for each
      <gi>moduleSpec</gi>
      element found.
      For example, the chapter documenting the TEI module for names and dates contains a module
      specification
      like the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-au"
        source="#SELF">
        <moduleSpec ident="namesdates">
          <idno type="FPI">Names and Dates</idno>
          <desc>Additional elements for names and dates</desc>
        </moduleSpec>
      </egXML>
      together with specifications for all the elements, classes, and patterns which make up that
      module,
      expressed using
      <gi>elementSpec</gi>
      ,
      <gi>classSpec</gi>
      , or
      <gi>macroSpec</gi>
      elements as appropriate.
      (These elements are discussed in section
      <ptr target="#TDcrystals"/>
      below.) Each of those
      specifications carries a
      <att>module</att>
      attribute, the value of which is
      <code>namesdates</code>
      . An
      ODD processor encountering the
      <gi>moduleSpec</gi>
      element above can thus generate a schema fragment for
      the TEI
      <ident type="module">namesdates</ident>
      module that includes declarations for all the elements
      (etc.) which reference it.
    </p>
    <p>
      In most realistic applications, it will be desirable to combine more than one module together
      to form a
      complete
      <term>schema</term>
      . A schema consists of references to one or more modules or specification
      groups, and may also contain explicit declarations or redeclarations of elements (see further
      <ptr target="#TDbuild"/>
      ). Any combination of modules can be used to create a schema
      <note place="bottom">
        The distinction between base and additional tagsets in earlier versions of the TEI scheme
        has not
        been carried forward into P5.
      </note>
    </p>
    <p>
      A schema can combine references to TEI modules with references to other (non-TEI) modules
      using
      different namespaces, for example to include mathematical markup expressed using MathML in a
      TEI
      document. By default, the effect of combining modules is to allow all of the components
      declared by the
      constituent modules to coexist (where this is syntactically possible: where it is not—for
      example,
      because of name clashes—a schema cannot be generated). It is also possible to over-ride
      declarations
      contained by a module, as further discussed in section
      <ptr target="#TDbuild"/>
    </p>
    <p>
      It is often convenient to describe and operate on sets of declarations smaller than the
      whole, and to
      document them in a specific order: such collections are called
      <term>specGrps</term>
      (specification
      groups). Individual
      <gi>specGrp</gi>
      elements are identified using the global
      <att>xml:id</att>
      attribute, and may then be referenced from any point in an ODD document using the
      <gi>specGrpRef</gi>
      element. This is useful if, for example, it is desired to describe particular groups of
      elements in a
      specific sequence. Note however that the order in which element declarations appear within the
      schema
      code generated from an ODD file element is not in general affected by the order of
      declarations within a
      <gi>specGrp</gi>
      .
    </p>
    <p>
      An ODD processor will generate a piece of schema code corresponding with the declarations
      contained by
      a
      <gi>specGrp</gi>
      element in the documentation being output, and a cross-reference to such a piece of
      schema code when processing a
      <gi>specGrpRef</gi>
      . For example, if the input text reads
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-yd"
        source="#NONE">
        <p>
          This module contains three red elements:
          <specGrp xml:id="RED">
            <elementSpec ident="beetroot">
              <!-- ... -->
            </elementSpec>
            <elementSpec ident="east">
              <!-- ... -->
            </elementSpec>
            <elementSpec ident="rose">
              <!-- ... -->
            </elementSpec>
          </specGrp>
          and two blue ones:
          <specGrp xml:id="BLUE">
            <elementSpec ident="sky">
              <!-- ... -->
            </elementSpec>
            <elementSpec ident="bayou">
              <!-- ... -->
            </elementSpec>
          </specGrp>
        </p>
      </egXML>
      then the output documentation will replace the two
      <gi>specGrp</gi>
      elements above with a
      representation of the schema code declaring the elements
      <gi scheme="imaginary">beetroot</gi>
      ,
      <gi scheme="imaginary">east</gi>
      , and
      <gi scheme="imaginary">rose</gi>
      and that declaring the elements
      <gi scheme="imaginary">sky</gi>
      and
      <gi scheme="imaginary">bayou</gi>
      respectively. Similarly, if the
      input text contains elsewhere a passage such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDmodules-egXML-oo"
        source="#NONE">
        <div>
          <head>An overview of the imaginary module</head>
          <p>
            The imaginary module contains declarations for coloured things:
            <specGrpRef target="#RED"/>
            <specGrpRef target="#BLUE"/>
          </p>
        </div>
      </egXML>
      then the
      <gi>specGrpRef</gi>
      elements may be replaced by an appropriate piece of reference text such as
      <q>The RED elements were declared in section 4.2 above</q>
      , or even by a copy of the relevant
      declarations. As stated above, the order of declarations within the imaginary module described
      above
      will not be affected in any way. Indeed, it is possible that the imaginary module will contain
      declarations not present in any specification group, or that the specification groups will
      refer to
      elements that come from different modules. Specification groups are always local to the
      document in
      which they are defined, and cannot be referenced externally (unlike modules).
    </p>
    <specGrp
      xml:id="TDSG2"
      n="Modules and Specification Groups">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/moduleSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/schemaSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrp.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/specGrpRef.xml"/>
      <!--&stringVal;-->
    </specGrp>
  </div>
  <div
    xml:id="TDcrystals"
    type="div2">
    <head>Specification Elements</head>
    <p>
      The following elements are used to specify elements, classes, patterns, and datatypes:
      <specList>
        <specDesc key="elementSpec"/>
        <specDesc
          atts="generate"
          key="classSpec"/>
        <specDesc key="macroSpec"/>
        <specDesc key="dataSpec"/>
      </specList>
    </p>
    <p>
      Unlike most elements in the TEI scheme, each of these
      <soCalled>specification elements</soCalled>
      has a
      fairly rigid internal structure consisting of a large number of child elements which are
      always
      presented in the same
      order.
      Furthermore, since these elements all describe markup objects in broadly similar ways, they
      have several
      child elements in common. In the remainder of this chapter, we discuss first the elements
      which are
      common to all the specification elements, and then those which are specific to a particular
      type.
    </p>
    <p>
      Specification elements may appear at any point in an ODD document, both between and within
      paragraphs
      as well as inside a
      <gi>specGrp</gi>
      element, but the specification element for any particular component
      may only appear once (except in the case where a modification is being defined; see further
      <ptr target="#TDbuild"/>
      ). The order in which they appear will not affect the order in which they are
      presented within any schema module generated from the document. In documentation
      mode, however, an ODD
      processor will output the schema declarations corresponding with a specification element at
      the point in
      the text where they are encountered, provided that they are contained by a
      <gi>specGrp</gi>
      element,
      <!--. It will usually be convenient to group such declarations
together in some kind of logical sequence using the <gi>specGrp</gi>
element -->
      as discussed in the previous section. An ODD processor will also associate all declarations
      found with
      the nominated module, thus including them within the schema code generated for that
      module, and it will
      also generate a full reference description for the object concerned in a catalogue of markup
      objects.
      These latter two actions always occur irrespective of whether or not the declaration is
      included in a
      <gi>specGrp</gi>
      .
    </p>
    <specGrp
      xml:id="TDSG3"
      n="Specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/elementSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/classSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/macroSpec.xml"/>
    </specGrp>
  </div>
  <div
    xml:id="TDcrystalsCE"
    type="div3">
    <head>Common Elements</head>
    <p>
      This section discusses the child elements common to all of the specification elements; some of
      these
      are defined in the core module (
      <ptr target="#COHTG"/>
      ). These child elements are used to specify the
      naming, description, exemplification, and classification of the specification elements.
    </p>
    <div
      xml:id="TDcrystalsCEdc"
      type="div4">
      <head>Description of Components</head>
      <p>
        <specList>
          <specDesc key="gloss"/>
          <specDesc key="desc"/>
          <specDesc
            atts="uri filter name predicate"
            key="equiv"/>
          <specDesc key="altIdent"/>
          <specDesc key="listRef"/>
          <specDesc key="remarks"/>
        </specList>
      </p>
      <p>
        The
        <gi>gloss</gi>
        element may be used to provide a brief explanation for the name of the object if
        this is not self-explanatory. For example, the specification for the element
        <gi>ab</gi>
        used to mark
        arbitrary blocks of text begins as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-gu">
          <elementSpec
            ident="ab"
            module="linking">
            <gloss>anonymous block</gloss>
            <!--... -->
          </elementSpec>
        </egXML>
        A
        <gi>gloss</gi>
        may also be supplied for an attribute name or an attribute value in similar
        circumstances:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-vf">
          <valList type="open">
            <valItem ident="susp">
              <gloss>suspension</gloss>
              <desc>
                the abbreviation provides the first letter(s) of the word or phrase, omitting the
                remainder.
              </desc>
            </valItem>
            <valItem ident="contr">
              <gloss>contraction</gloss>
              <desc>the abbreviation omits some letter(s) in the middle.</desc>
            </valItem>
            <!--...-->
          </valList>
        </egXML>
      </p>
      <p>
        Note that the
        <gi>gloss</gi>
        element is needed to explain the significance of the identifier for an
        item only when this is not apparent, for example because it is abbreviated, as in the above
        example.
        It should not be used to provide a full description of the intended meaning (this is the
        function of
        the
        <gi>desc</gi>
        element), nor to comment on equivalent values in other schemes (this is the purpose
        of the
        <gi>equiv</gi>
        element), nor to provide alternative versions of the
        <att>ident</att>
        attribute
        value in other languages (this is the purpose of the
        <gi>altIdent</gi>
        element).
      </p>
      <p>
        The contents of the
        <gi>desc</gi>
        element provide a brief characterization of the intended function
        of the object being documented in a form that permits its quotation out of context, as in
        the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ly">
          <elementSpec
            ident="foreign"
            module="core">
            <!--... -->
            <desc
              xml:lang="en"
              versionDate="2007-07-21">
              identifies a word or phrase as belonging to some
              language other than that of the surrounding text.
            </desc>
            <!--... -->
          </elementSpec>
        </egXML>
        By convention, a
        <gi>desc</gi>
        element begins with a verb such as
        <mentioned>contains</mentioned>
        ,
        <mentioned>indicates</mentioned>
        ,
        <mentioned>specifies</mentioned>
        , etc. and contains a single
        clause.
      </p>
      <p>
        Both the
        <gi>gloss</gi>
        and
        <gi>desc</gi>
        elements (in
        addition to
        <gi>exemplum</gi>
        ,
        <gi>remarks</gi>
        , and
        <gi>valDesc</gi>
        ) are members of
        <ident type="class">att.translatable</ident>
        , and thus carry the
        <att>versionDate</att>
        attributre. Where specifications are
        supplied in multiple languages, these elements may be repeated
        as often as needed. Each such element should carry both an
        <att>xml:lang</att>
        and a
        <att>versionDate</att>
        attribute to
        indicate the language used and the date on which the
        translated text was last checked against its source.
      </p>
      <xi:include href="../../Specs/att.translatable.xml"/>
      <p>
        The
        <gi>equiv</gi>
        element is used to document equivalencies between the concept represented by this
        object and the same concept as described in other schemes or ontologies. The
        <att>uri</att>
        attribute
        is used to supply a pointer to some location where such external concepts are defined. For
        example, to
        indicate that the TEI
        <gi>death</gi>
        element corresponds to the concept defined by the CIDOC CRM
        category E69, the declaration for the former might begin as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-jz"
          source="#UND">
          <elementSpec
            ident="death"
            module="namesdates">
            <equiv
              name="E69"
              uri="http://cidoc.ics.forth.gr/"/>
            <desc>
              <!--... -->
            </desc>
          </elementSpec>
        </egXML>
      </p>
      <p>
        The
        <gi>equiv</gi>
        element may also be used to map newly-defined elements onto existing constructs in
        the TEI, using the
        <att>filter</att>
        and
        <att>name</att>
        attributes to point to an implementation of
        the mapping. This is useful when a TEI customization (see
        <ptr target="#MD"/>
        ) defines
        <soCalled>shortcuts</soCalled>
        for convenience of data entry or markup readability. For example,
        suppose that in some TEI customization an element
        <gi scheme="imaginary">bo</gi>
        has been defined
        which is conceptually equivalent to the standard markup construct
        <tag>hi rend='bold'</tag>
        . The
        following declarations would additionally indicate that instances of the
        <gi scheme="imaginary">bo</gi>
        element can be converted to canonical TEI by obtaining a filter from the URI specified, and
        running the procedure with the name
        <ident>bold</ident>
        . The
        <att>mimeType</att>
        attribute specifies
        the language (in this case XSL) in which the filter is written:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-mf">
          <elementSpec
            ident="bo"
            ns="http://www.example.com/ns/nonTEI">
            <equiv
              filter="http://www.example.com/equiv-filter.xsl"
              mimeType="text/xsl"
              name="bold"/>
            <gloss>bold</gloss>
            <desc>contains a sequence of characters rendered in a bold face.</desc>
            <!-- ... -->
          </elementSpec>
        </egXML>
      </p>
      <p>
        The
        <gi>altIdent</gi>
        element is used to provide an alternative name for an object, for example using
        a different natural language. Thus, the following might be used to indicate that the
        <gi>abbr</gi>
        element should be identified using the German word
        <foreign>Abkürzung</foreign>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-aq"
          xml:lang="de">
          <elementSpec
            ident="abbr"
            mode="change">
            <altIdent xml:lang="de">Abkürzung</altIdent>
            <!--...-->
          </elementSpec>
        </egXML>
        In the same way, the following specification for the
        <gi>graphic</gi>
        element indicates that the
        attribute
        <att>url</att>
        may also be referred to using the alternate identifier
        <ident>href</ident>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-ic"
          xml:lang="und">
          <elementSpec
            ident="graphic"
            mode="change">
            <attList>
              <attDef
                ident="url"
                mode="change">
                <altIdent>href</altIdent>
              </attDef>
              <!-- ... -->
            </attList>
          </elementSpec>
        </egXML>
      </p>
      <p>
        By default, the
        <gi>altIdent</gi>
        of a component is identical to the value of its
        <att>ident</att>
        attribute.
      </p>
      <p>
        The
        <gi>remarks</gi>
        element contains any additional commentary about how the item concerned may be
        used, details of implementation-related issues, suggestions for other ways of treating
        related
        information etc., as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-su">
          <elementSpec
            ident="foreign"
            module="core">
            <!--... -->
            <remarks>
              <p>
                This element is intended for use only where no other element is available to mark
                the phrase
                or words concerned. The global
                <att>xml:lang</att>
                attribute should be used in preference to
                this element where it is intended to mark the language of the whole of some text
                element.
              </p>
              <p>
                The
                <gi>distinct</gi>
                element may be used to identify phrases belonging to sublanguages or
                registers not generally regarded as true languages.
              </p>
            </remarks>
            <!--... -->
          </elementSpec>
        </egXML>
      </p>
      <p>
        A specification element will usually conclude with a list of references, each tagged using
        the
        standard
        <gi>ptr</gi>
        element, and grouped together into a
        <gi>listRef</gi>
        element: in the case of
        the
        <gi>foreign</gi>
        element discussed above, the list is as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEdc-egXML-wm"
          xml:lang="und"
          source="#UND">
          <listRef>
            <ptr target="#COHQHF"/>
          </listRef>
        </egXML>
        where the value
        <val>COHQF</val>
        is the identifier of the section in these Guidelines where this
        element is fully documented.
      </p>
    </div>
    <div
      xml:id="TDeg"
      type="div4">
      <head>Exemplification of Components</head>
      <p>
        <specList>
          <specDesc key="exemplum"/>
          <specDesc key="eg"/>
          <specDesc
            atts="valid source"
            key="egXML"/>
        </specList>
      </p>
      <p>
        The
        <gi>exemplum</gi>
        element is used to combine a single illustrative example with an optional
        paragraph of commentary following or preceding it. The illustrative example itself may be
        marked up
        using either the
        <gi>eg</gi>
        or the
        <gi>egXML</gi>
        element.
      </p>
      <p>
        The
        <att>source</att>
        attribute may be used on either element to indicate the source from which an
        example is taken, typically by means of a pointer to an entry in an associated
        bibliography, as in the
        following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDeg-egXML-bv"
          xml:lang="fr">
          &lt; exemplum versionDate="2008-04-06" xml:lang="fr" &gt; &lt; p &gt; L'element &lt; gi &gt; foreign &lt; /gi &gt; s'applique également
          aux termes considerés étrangers. &lt; /p &gt; &lt; egXML
          xmlns="http://www.tei-c.org/ns/Examples" source="#fr-ex-Queneau_Journ" &gt; &lt; p &gt; Pendant
          ce temps-là, dans le bureau du rez- de-chaussée, les secrétaires faisaient du &lt; foreign
          xml:lang="en" &gt; hulla-hoop &lt; /foreign &gt; . &lt; /p &gt; &lt; /egXML &gt; &lt; /exemplum &gt;
        </egXML>
      </p>
      <p>
        When, as here, an example contains valid XML markup, the
        <gi>egXML</gi>
        element should be used. In
        such a case, it will clearly be necessary to distinguish the markup within the example from
        the markup
        of the document itself. In an XML environment, this is easily done by using a different name
        space for
        the content of the
        <gi>egXML</gi>
        element. For example:
        <eg
          xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This <term>recursion</term> is 
  giving me a headache.</egXML></p>]]></eg>
      </p>
      <p>
        Alternatively, the XML tagging within an example may be
        <soCalled>escaped</soCalled>
        , either by using
        entity references to represent the opening angle bracket, or by wrapping the whole example
        in a CDATA
        marked section:
        <eg
          xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This &lt;term&gt;recursion&lt;/term&gt; is 
  giving me a headache.</egXML></p>]]></eg>
        or, equivalently:
        <eg
          xml:space="preserve"><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
  This <term>recursion</term> is 
  giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
        However, escaping the markup in this way will make it impossible to validate, and should
        therefore
        generally be avoided.
      </p>
      <p>
        If the XML contained in an example is not well-formed then it must either be enclosed in a
        CDATA
        marked section, or
        <soCalled>escaped</soCalled>
        as above: this applies whether the
        <gi>eg</gi>
        or
        <gi>egXML</gi>
        is used. The
        <att>valid</att>
        attribute on
        <gi>egXML</gi>
        may be used to indicate the
        XML validity of the example with respect to some schema, as being valid, invalid, or
        feasibly valid.
      </p>
      <p>
        The
        <gi>egXML</gi>
        element should not be used to tag non-XML examples: the general purpose
        <gi>eg</gi>
        or
        <gi>q</gi>
        elements should be used for such purposes.
      </p>
    </div>
    <div
      xml:id="TDcrystalsCEcl"
      type="div4">
      <head>Classification of Components</head>
      <p>
        In the TEI scheme elements are assigned to one or more
        <term>classes</term>
        , which may themselves
        have subclasses. The following elements are used to indicate class membership:
        <specList>
          <specDesc key="classes"/>
          <specDesc
            atts="key"
            key="memberOf"/>
        </specList>
      </p>
      <p>
        The
        <gi>classes</gi>
        element appears within either the
        <gi>elementSpec</gi>
        or
        <gi>classSpec</gi>
        element. It specifies the classes of which the element or class concerned is a member by
        means of one
        or more
        <gi>memberOf</gi>
        child elements. Each such element references a class by means of its
        <att>key</att>
        attribute. Classes themselves are defined by the
        <gi>classSpec</gi>
        element described
        in section
        <ptr target="#TDCLA"/>
        below.
      </p>
      <p>
        For example, to show that the element
        <gi>gi</gi>
        is a member of the class
        <ident type="class">model.phrase.xml</ident>
        , the
        <gi>elementSpec</gi>
        which documents this element contains the
        following
        <gi>classes</gi>
        element:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDcrystalsCEcl-egXML-tu"
          xml:lang="und"
          source="#UND">
          <classes>
            <memberOf key="model.phrase.xml"/>
          </classes>
        </egXML>
      </p>
      <specGrp
        xml:id="TDSG4"
        n="Common specification elements">
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/remarks.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/listRef.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/exemplum.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/classes.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/memberOf.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/equiv.xml"/>
        <include
          xmlns="http://www.w3.org/2001/XInclude"
          href="../../Specs/altIdent.xml"/>
      </specGrp>
    </div>
  </div>
  <div
    xml:id="TDTAG"
    type="div3">
    <head>Element Specifications</head>
    <p>
      The
      <gi>elementSpec</gi>
      element is used to document an element
    type, together with its associated attributes. In addition to the
    elements listed above, it may contain the following subcomponents:
      <specList>
        <specDesc
          atts="autoPrefix"
          key="content"/>
        <specDesc
          atts="scheme"
          key="constraintSpec"/>
        <specDesc
          atts="org"
          key="attList"/>
        <specDesc
          atts="behaviour"
          key="model"/>
      </specList>
    </p>
    <p>These subcomponents are discussed in the following sections.</p>
    <div xml:id="DEFCON">
      <head>Defining Content Models</head>
      <p>
        As described in
        <ptr target="#SG132"/>
        and
        <ptr target="#SG143"/>
        , the
        <term>content</term>
        of the element being
      defined — that is, what elements are allowed inside it, and in
      what order they are permitted — is described by its
        <term>content model</term>
        . The content model is defined by the
        <gi>content</gi>
        child of
        <gi>elementSpec</gi>
        . There are three
      distinctly different ways of specifying a content model:
        <list rend="bulleted">
          <item>
            The content model can be described using TEI elements
        defined by this chapter, as discussed in
            <ptr target="#DEFCONTEI"/>
            immediately below. Two such TEI elements
        that may be used to define a content model are
            <gi>dataRef</gi>
            and
            <gi>valList</gi>
            . But because these are
        most often used to define attribute values, they are discussed
        separately near the beginning and towards the end of
            <ptr target="#TDATTvs"/>
            , respectively.
          </item>
          <item>
            Alternatively, and primarily for backwards
        compatibility, the content model may be expressed using a
        RELAX NG pattern. This is discussed in
            <ptr target="#TDTAGCONT"/>
            , below.
          </item>
          <item>
            Lastly, content models may be expressed using a schema
        language other than TEI or RELAX NG, but no further
        recommendations on doing so are provided by these
        Guidelines.
          </item>
        </list>
      </p>
      <div xml:id="DEFCONTEI">
        <head>Defining Content Models: TEI</head>
        <p>
          In the simplest case, the content model of an element may
        be expressed using a single
          <gi>empty</gi>
          element as the only
        child of
          <gi>content</gi>
          . This describes the element being
        defined as
          <term>empty</term>
          , meaning a valid instance of
        said element can not have any content.
          <note place="bottom">
            It
        would still be allowed to contain comments or processing
        instructions, as these are not considered part of the content
        model.
          </note>
          <specList>
            <specDesc key="empty"/>
          </specList>
        </p>
        <p>
          More commonly, one or more of the following elements are used
      to define a content model:
          <specList>
            <specDesc key="elementRef"/>
            <specDesc key="anyElement"/>
            <specDesc key="classRef"/>
            <specDesc key="macroRef"/>
          </specList>
        </p>
        <p>
          An
          <gi>elementRef</gi>
          provides the name of an element which
      may appear at a certain point in a content model. An
          <gi>anyElement</gi>
          also asserts that an element may appear at a
      certain point in a content model, but rather than providing the
      name of a particular element type that may appear, any element
      regardless of its name may appear (and may have any attributes).
      A
          <gi>classRef</gi>
          provides the name of a model class, members
      of which may appear at a certain point in content model.
          <note place="bottom">
            The
            <gi>classRef</gi>
            element may be used to
      refer to attribute classes, but this should not be done within a
            <gi>content</gi>
            .
          </note>
          A
          <gi>macroRef</gi>
          provides the name
      of a predefined macro, the expansion of which is to be inserted
      at a certain point in a content model.
        </p>
        <p>
          These three elements are all members of an attribute class
      which provides attributes that further modify their significance
      as follows:
          <specList>
            <specDesc
              atts="minOccurs maxOccurs"
              key="att.repeatable"/>
          </specList>
        </p>
        <p>
          Additionally, three wrapper elements are provided to indicate
      whether the components listed as their children form a sequence,
      an alternation, or are interleaved:
          <specList>
            <specDesc key="sequence"/>
            <specDesc key="alternate"/>
            <specDesc key="interleave"/>
          </specList>
          Note, however, that current ODD processing software will
      not be able to convert a content model that uses
          <gi>interleave</gi>
          to a DTD. These
          <title>Guidelines</title>
          recommend against
      using
          <gi>interleave</gi>
          when generating XSD schemas, as not
      all cases of interleave can be expressed in XSD (especially
      those that are likely to be the most useful).
        </p>
        <p>
          These three wrapper elements are also members of
          <ident type="class">att.repeatable</ident>
          . References listed as
      children of
          <gi>sequence</gi>
          must appear in the order and
      cardinality specified whereas references listed as children
      of
          <gi>interleave</gi>
          may appear in any order. Only one of the 
      references listed as children of
          <gi>alternate</gi>
          may appear, although the
      cardinality of the
          <gi>alternate</gi>
          itself applies. Thus the
      following fanciful content model permits either any number of
          <gi>ptr</gi>
          elements (except zero) or any number of
          <gi>ref</gi>
          elements (except zero); at least one element must
      be present, but having both a
          <gi>ptr</gi>
          and a
          <gi>ref</gi>
          would be
      invalid.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-hd"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <elementRef
                  key="ptr"
                  maxOccurs="unbounded"
                  minOccurs="1"/>
                <elementRef
                  key="ref"
                  maxOccurs="unbounded"
                  minOccurs="1"/>
              </alternate>
            </content>
          </egXML>
          However, the following content model permits any number of
      either
          <gi>ptr</gi>
          or
          <gi>ref</gi>
          elements (except zero); one
      element must be present, and having both
          <gi>ptr</gi>
          elements
      and
          <gi>ref</gi>
          elements (even intermixed) would be valid.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-em"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate
                maxOccurs="unbounded"
                minOccurs="1">
                <elementRef key="ptr"/>
                <elementRef key="ref"/>
              </alternate>
            </content>
          </egXML>
        </p>
        <p>
          The
          <gi>sequence</gi>
          ,
          <gi>alternate</gi>
          , and
          <gi>interleave</gi>
          elements may be used in combination with great expressive power. For example, in
      the following example, which might be imagined as a clean
      replacement for the content of the
          <gi>choice</gi>
          element, one
      and only one of the element pairs
          <gi>sic</gi>
          and
          <gi>corr</gi>
          ,
          <gi>orig</gi>
          and
          <gi>reg</gi>
          , or
          <gi>abbr</gi>
          and
          <gi>expan</gi>
          is allowed, in each case only
      in the order specified.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <sequence>
                  <elementRef key="sic"/>
                  <elementRef key="corr"/>
                </sequence>
                <sequence>
                  <elementRef key="orig"/>
                  <elementRef key="reg"/>
                </sequence>
                <sequence>
                  <elementRef key="abbr"/>
                  <elementRef key="expan"/>
                </sequence>
              </alternate>
            </content>
          </egXML>
          In the above example, the alternation of element pairs must be
      encoded in the order specified (for example,
          <gi>sic</gi>
          and then
          <gi>corr</gi>
          ). In the next example, which also might be
      imagined as a clean replacement for the content of the
          <gi>choice</gi>
          element, this restriction is removed. That is,
      one and only one of the element pairs
          <gi>sic</gi>
          and
          <gi>corr</gi>
          ,
          <gi>orig</gi>
          and
          <gi>reg</gi>
          , or
          <gi>abbr</gi>
          and
          <gi>expan</gi>
          is allowed, but in each case the members
      of the pair may occur in either order.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <interleave>
                  <elementRef key="sic"/>
                  <elementRef key="corr"/>
                </interleave>
                <interleave>
                  <elementRef key="orig"/>
                  <elementRef key="reg"/>
                </interleave>
                <interleave>
                  <elementRef key="abbr"/>
                  <elementRef key="expan"/>
                </interleave>
              </alternate>
            </content>
          </egXML>
        </p>
        <p>
          This next example, which might be imagined as a
      clean replacement for the content of the
          <gi>person</gi>
          element, declares that the element must contain one
          <gi>persName</gi>
          element, either both
          <gi>birth</gi>
          and
          <gi>death</gi>
          elements (in that order) or a single
          <gi>floruit</gi>
          element, and one
          <gi>note</gi>
          element in any
      order:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:lang="und"
            source="#NONE">
            <content>
              <interleave>
                <elementRef key="persName"/>
                <alternate
                  maxOccurs="1"
                  minOccurs="0">
                  <sequence>
                    <elementRef key="birth"/>
                    <elementRef key="death"/>
                  </sequence>
                  <elementRef key="floruit"/>
                </alternate>
                <elementRef key="note"/>
              </interleave>
            </content>
          </egXML>
          In the following example, which might be imagined as a clean
      replacement for the content of the
          <gi>address</gi>
          element, the
      encoder is given a choice of either:
          <list>
            <item>
              a single
              <gi>street</gi>
              followed by a single
              <gi>placeName</gi>
              followed by a single
              <gi>postCode</gi>
              followed by an optional
              <gi>country</gi>
              , or
            </item>
            <item>
              2, 3, or 4
              <gi>addrLine</gi>
              elements.
            </item>
          </list>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="DEFCONTEI-egXML-lm"
            xml:lang="und"
            source="#NONE">
            <content>
              <alternate>
                <sequence>
                  <elementRef key="street"/>
                  <elementRef key="placeName"/>
                  <elementRef key="postCode"/>
                  <elementRef
                    key="country"
                    maxOccurs="1"
                    minOccurs="0"/>
                </sequence>
                <elementRef
                  key="addrLine"
                  maxOccurs="4"
                  minOccurs="2"/>
              </alternate>
            </content>
          </egXML>
        </p>
        <p>
          In addition to expressing where certain elements, members of
      a class of elements, or constructs matching a predefined macro
      may occur inside an element, a content model may permit a string
      of zero or more Unicode characters to occur at a certain point
      in the content model. This is indicated by supplying the element
          <gi>textNode</gi>
          within the
          <gi>content</gi>
          element.
          <specList>
            <specDesc key="textNode"/>
          </specList>
          If nothing but a
          <gi>textNode</gi>
          element is present inside a
          <gi>content</gi>
          element, valid instances of the element being
      defined may contain a sequence of zero or more Unicode
      characters, but may not contain any elements.
          <note place="bottom">
            This content model is not used very often in the
      TEI scheme. Because only Unicode characters are permitted, there
      is no way to record characters that are not (yet) represented in
      Unicode. Thus in TEI instead of
            <gi>textNode</gi>
            we often use a
      reference to
            <ident type="macro">macro.xtext</ident>
            which
      permits both Unicode characters and the
            <gi>g</gi>
            element.
          </note>
        </p>
      </div>
      <div xml:id="TDTAGCONT">
        <head>Defining Content Models: RELAX NG</head>
        <p>
          Element content models may also be defined using RELAX NG
      patterns. Here is a very simple example
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-sj"
            xml:lang="und"
            source="#UND">
            <content>
              <rng:text/>
            </content>
          </egXML>
          The element within whose specification element this
          <gi>content</gi>
          element appears will have a content model which
      is expressed in RELAX NG as
          <code>text</code>
          , using the RELAX
      NG namespace. This model will be copied unchanged to the output
      when RELAX NG schemas are being generated. When an XML DTD is
      being generated, an equivalent declaration (in this case
          <code>(#PCDATA)</code>
          ) will be output.
        </p>
        <p>
          Here is a more complex example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-qx"
            xml:lang="und"
            source="#UND">
            <content>
              <rng:group>
                <rng:ref name="fileDesc"/>
                <rng:zeroOrMore>
                  <rng:ref name="model.teiHeaderPart"/>
                </rng:zeroOrMore>
                <rng:optional>
                  <rng:ref name="revisionDesc"/>
                </rng:optional>
              </rng:group>
            </content>
          </egXML>
          This is the content model for the
          <gi>teiHeader</gi>
          element, expressed in the RELAX NG syntax, which
        again is copied unchanged to the output during schema generation. The equivalent DTD
          notation
        generated from this is
          <code>(fileDesc, (%model.teiHeaderPart;)*, revisionDesc?)</code>
          .
        </p>
        <p>
          The RELAX NG language does not formally distinguish element names, attribute names, class
          names, or
        macro names: all names are patterns which are handled in the same way, as the above example
          shows.
        Within the TEI scheme, however, different naming conventions are used to distinguish amongst
          the
        objects being named. Unqualified names (
          <code>fileDesc</code>
          ,
          <code>revisionDesc</code>
          ) are always
        element names. Names prefixed with
          <code>model.</code>
          or
          <code>att.</code>
          (e.g.
          <ident type="class">model.teiHeaderPart</ident>
          and
          <ident type="class">att.typed</ident>
          ) are always class names. In
        DTD language, classes are represented by parameter entities (
          <code>%model.teiHeaderPart;</code>
          in the
        above example); see further
          <ptr target="#ST"/>
          .
        </p>
        <p>
          The RELAX NG pattern names generated by an ODD processor by default include a special
          prefix, the
        default value for which is set using the
          <att>prefix</att>
          attribute on
          <gi>schemaSpec</gi>
          .
          <!--or
<gi>moduleSpec</gi> as appropriate. -->
          The purpose of this is to ensure that the pattern name
        generated is uniquely identified as belonging to a particular schema, and thus avoid name
          clashes. For
        example, in a RELAX NG schema combining the TEI element
          <gi>ident</gi>
          with another element called
          <gi>ident</gi>
          from some other vocabulary, the former will be defined by a pattern called
          <code>TEI_ident</code>
          rather than simply
          <code>ident</code>
          . Most of the time, this behaviour is
        entirely transparent to the user; the one occasion when it is not will be where a content
          model
        (expressed using RELAX NG syntax) needs explicitly to reference either the TEI
          <gi>ident</gi>
          or the
        other one. In such a situation, the
          <att>autoPrefix</att>
          attribute on
          <gi>content</gi>
          may be used.
        For example, suppose that we wish to define a content model for
          <gi>term</gi>
          which permits either a
        TEI
          <gi>ident</gi>
          or the
          <gi>ident</gi>
          defined by some other vocabulary. A suitable content model
        would be generated from the following
          <gi>content</gi>
          element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDTAGCONT-egXML-ww"
            xml:lang="und"
            source="#UND">
            <content autoPrefix="false">
              <rng:choice>
                <rng:ref name="TEI_ident"/>
                <rng:ref name="ident"/>
              </rng:choice>
            </content>
          </egXML>
        </p>
      </div>
    </div>
    <div xml:id="TDTAGCONS">
      <head>Additional Constraints</head>
      <p>
        In addition to the
        <gi>content</gi>
        element, a set of general
        <gi>constraintSpec</gi>
        elements can be
        used to express rules about the validity of an element. Like some other specification
        elements, they
        are identifiable (using the
        <att>ident</att>
        attribute) in order that a TEI customization may
        override, delete, or change them individually. Each
        <gi>constraintSpec</gi>
        can be expressed in any
        notation which is found useful; the notation used must be recorded using the
        <att>scheme</att>
        attribute.
      </p>
      <p>
        Schematron is an ISO standard (
        <ref target="#ISO-19757-3">ISO/IEC 19757-3:2006</ref>
        ) that defines a
        simple XML vocabulary for an
        <soCalled>assertion language</soCalled>
        which provides a powerful way of
        expressing constraints on the content of any XML document in addition to those provided by
        other
        schema languages. Such constraints can be embedded within a TEI schema
        specification — including
        a TEI customization specification — using the methods exemplified in this chapter.
        <note place="bottom">
          Indeed, these
          <title>Guidelines</title>
          themselves include many additional constraints
        which are expressed in the ISO Schematron language using this mechanism. A conformant TEI
          document
        should respect these constraints, although automatic validation of them may not be possible
          for all
        processors.
        </note>
        An ODD processor will typically process any
        <gi>constraintSpec</gi>
        elements in a TEI
        specification whose
        <att>scheme</att>
        attribute indicates that they are expressed in Schematron to
        create an ISO Schematron schema which may be used to validate document instances. The ISO
        Schematron
        schema may be a free-standing document, or may be embedded in the RELAX NG schema output of
        the ODD
        processor.
      </p>
      <p>
        Constraints are generally used to model local rules which may be outside the scope of the
        target
        schema language. For example, in earlier versions of these Guidelines several constraints on
        the usage
        of the attributes of the TEI element
        <gi>relation</gi>
        were expressed informally as follows:
        <q>
          only
          one of the attributes
          <att>active</att>
          and
          <att>mutual</att>
          may be supplied; the attribute
          <att>passive</att>
          may be supplied only if the attribute
          <att>active</att>
          is supplied.
        </q>
        . In the
        current version of the Guidelines, constraint specifications expressed as Schematron rules
        have been
        added, as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ah">
          <constraintSpec
            ident="ref-or-key-or-name"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:assert test="@ref or @key or @name">
                  One of the attributes @name, @ref, or @key must be supplied.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec
            ident="active-mutual"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report test="@active and @mutual">
                  Only one of the attributes @active and @mutual may be supplied.
                </sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>

          <constraintSpec
            ident="active-passive"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:relation">
                <sch:report test="@passive and not(@active)">
                  the attribute @passive may be supplied only if the attribute @active is supplied.
                </sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>
        Note that the
        <q>tei:</q>
        prefix needs to be bound to the TEI
      namespace using the Schematron language
        <gi scheme="Schematron">ns</gi>
        element. This can be done using the
        <gi>constraintDecl</gi>
        element, which may appear in either the
        <gi>encodingDesc</gi>
        or
        <gi>schemaSpec</gi>
        element. A
        <gi>constraintDecl</gi>
        contains declarations specific to all
      the
        <gi>constraintSpec</gi>
        elements in the current TEI document
      whose
        <att>scheme</att>
        matches that of the
        <gi>constraintDecl</gi>
        .
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          source="#NONE">
          <constraintDecl
            queryBinding="xslt3"
            scheme="schematron">
            <sch:ns
              prefix="tei"
              uri="http://www.tei-c.org/ns/1.0"/>
            <sch:ns
              prefix="xi"
              uri="http://www.w3.org/2001/XInclude"/>
            <sch:let
              name="edition"
              value="substring-before( /*/tei:teiHeader//tei:editionStmt/tei:edition/@n, '.')"/>
            <sch:let
              name="uses_old_encoding"
              value="$edition cast as xs:integer lt 3"/>
          </constraintDecl>
        </egXML>
        In this example the Schematron query language binding is set (to
        <val>xslt3</val>
        ) for use by a Schematron processor, two
      namespace prefixes are bound to namespace URIs for later use within
        <gi>constraint</gi>
        elements, and the
        <code>$uses_old_encoding</code>
        variable is set (to either
        <code>true()</code>
        or
        <code>false()</code>
        ) so that Schematron
      assertions elsewhere in the TEI document can easily test whether
      the edition number of the document being checked is 3 or more. (Presumably
      in this project there are minor encoding differences between the older
      and newer editions which do not merit an entirely different
      schema, but do merit the occasional different constraint.)
      </p>
      <p>
        The following two examples are written presuming that the
        <gi>constraintDecl</gi>
        above is in force, that is that the
      Schematron processor will use an
        <val>xslt3</val>
        binding, that
        <q>tei:</q>
        is bound to the TEI namespace, that
        <q>xi:</q>
        is
      bound to the XInclude namespace, and that the variable
        <code>$uses_old_encoding</code>
        is defined as a boolean. The
      first example models the constraint that a TEI
        <gi>div</gi>
        must
      contain either no subdivisions or at least two of them, with the
      added complication that larger subdivisions are provided as
      separate
        <name>
          sect
          <emph>NN</emph>
          .xml
        </name>
        files read in
      using XInclude:
        <egXML xmlns="http://www.tei-c.org/ns/Examples">
          <constraintSpec
            ident="subclauses"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:div">
                <sch:report test="count( tei:div | xi:include[ contains( @href, 'sect') ] ) eq 1">
                  If it contains any
                subdivisions, a division must contain at least two of them.
                </sch:report>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
        The second example demonstrates that Schematron rules are also useful
      where an application needs to enforce rules on attribute values,
      in this case checking that various types of
        <gi>title</gi>
        are provided
      in the TEI header:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ew">
          <constraintSpec
            ident="introtitle"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader">
                <sch:assert test="tei:fileDesc/tei:titleStmt/tei:title[@type='introductory']">
                  An introductory component of the title is expected.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
          <constraintSpec
            ident="maintitle"
            scheme="schematron">
            <constraint>
              <sch:rule context="tei:teiHeader[ $uses_old_encoding ]">
                <sch:assert test="tei:fileDesc/tei:titleStmt/tei:title[@type eq 'main']">
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
              <sch:rule context="tei:teiHeader[ not( $uses_old_encoding ) ]">
                <sch:assert test="tei:fileDesc/tei:titleStmt/tei:title[ not( @type eq 'sub' ) ]">
                  A main title must be supplied.
                </sch:assert>
              </sch:rule>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>
        As a further example, Schematron may be used to enforce rules applicable to a TEI document
        which is
        going to be rendered into accessible HTML, for example to check that some sort of content is
        available
        from which the
        <att scheme="HTML">alt</att>
        attribute of an HTML
        <gi scheme="HTML">img</gi>
        can be
        created:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-wn">
          <constraintSpec
            ident="alt"
            scheme="schematron">
            <constraint>
              <sch:pattern id="altTags">
                <sch:rule context="tei:figure">
                  <sch:assert test="tei:figDesc or tei:head">
                    You should provide information in a &lt; figure> from
                    which we can construct an @alt attribute in HTML.
                  </sch:assert>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
        Schematron rules can also be used to enforce other HTML accessibility rules about
        tables; note here
        the use of a report and an assertion within one pattern:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-ym">
          <constraintSpec
            ident="tables"
            scheme="schematron">
            <constraint>
              <sch:pattern id="Tables">
                <sch:rule context="tei:table">
                  <sch:assert test="tei:head">
                    A &lt; table &gt; should have a caption, using a &lt; head &gt; element.
                  </sch:assert>
                  <sch:report test="parent::tei:body">
                    Do not use tables to lay out the document body.
                  </sch:report>
                </sch:rule>
              </sch:pattern>
            </constraint>
          </constraintSpec>
        </egXML>
      </p>
      <p>
        Constraints can be expressed using any convenient language.
      The following example uses a pattern matching language called
      SPITBOL to express the requirement that title and author should
      be different.
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDTAGCONS-egXML-gy">
          <constraintSpec
            ident="title_ne_author"
            scheme="SPITBOL">
            <constraint>
              (output = leq(title,author) "title and author cannot be the same")
            </constraint>
          </constraintSpec>
        </egXML>
        Note that the value of
        <att>scheme</att>
        is
        <val>SPITBOL</val>
        . In order to properly constrain and
        document the values of
        <att>scheme</att>
        used in their
        customization file, a project may wish to create a
        customization that (among other things) adds and explains this
        value for use in validating their customization file. Thus
        using schemes other than those provided for by the TEI
        (currently only
        <val>schematron</val>
        ) may require somewhat
        more effort when creating a customization file. Such private
        schemes will generally be even more problematic on
        implementation of the constraints themselves, as it may
        require significant programming work. The TEI only provides
        this capability for the suggested value
        (
        <val>schematron</val>
        ).
      </p>
    </div>
    <div
      xml:id="TDATT"
      type="div3">
      <head>Attribute List Specification</head>
      <p>
        The
        <gi>attList</gi>
        element is used to document information about a collection of attributes, either
        within an
        <gi>elementSpec</gi>
        , or within a
        <gi>classSpec</gi>
        . An attribute list can be organized
        either as a group of attribute definitions, all of which are understood to be available, or
        as a
        choice of attribute definitions, of which only one is understood to be available. An
        attribute list
        may thus contain nested attribute lists.
      </p>
      <p>
        The attribute
        <att>org</att>
        is used to indicate whether its child
        <gi>attDef</gi>
        elements are all
        to be made available, or whether only one of them may be used. For example, the attribute
        list for the
        element
        <gi>moduleRef</gi>
        contains a nested attribute list to indicate that either the
        <att>include</att>
        or the
        <att>except</att>
        attribute may be supplied, but not both:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDATT-egXML-op"
          xml:lang="und"
          source="#UND"
          valid="feasible">
          <attList>
            <!-- other attribute definitions here -->
            <attList org="choice">
              <attDef ident="include">
                <!-- definition for the include attribute -->
              </attDef>
              <attDef ident="except">
                <!-- definition for the except attribute -->
              </attDef>
            </attList>
          </attList>
        </egXML>
      </p>
      <p>
        The
        <gi>attDef</gi>
        element is used to document a single attribute, using an appropriate selection
        from the common elements already mentioned and the following
        <!--which are specific to attributes-->
        :
        <specList>
          <specDesc
            atts="usage"
            key="attDef"/>
          <specDesc
            atts="minOccurs maxOccurs"
            key="datatype"/>
          <specDesc key="dataRef"/>
          <specDesc key="defaultVal"/>
          <specDesc key="valDesc"/>
          <specDesc key="valList"/>
          <specDesc key="valItem"/>
        </specList>
      </p>
      <p>
        The
        <gi>attList</gi>
        within an
        <gi>elementSpec</gi>
        is used to specify only the attributes which are
        specific to that particular element. Instances of the element may carry other attributes
        which are
        declared by the classes of which the element is a member. These extra attributes, which are
        shared by
        other elements, or by all elements, are specified by an
        <gi>attList</gi>
        contained within a
        <gi>classSpec</gi>
        element, as described in section
        <ptr target="#TDCLA"/>
        below.
      </p>
      <div
        xml:id="TD-datatypes"
        type="div4">
        <head>Datatypes</head>
        <p>
          The
          <soCalled>datatype</soCalled>
          (i.e. the kind of value) for an attribute may be specified using
          the elements
          <gi>datatype</gi>
          and
          <gi>dataRef</gi>
          . A datatype may be defined in any of the
          following three ways:
          <list>
            <item>
              by reference to an existing TEI datatype definition, itself defined by a
              <gi>dataSpec</gi>
              ;
            </item>
            <item>
              by use of its name in
              <ref target="#XSD2">
                XML Schema
            Part 2: Datatypes Second Edition
              </ref>
              , the widely used
            datatype library maintained by the W3C as part of
            the definition of its schema language;
            </item>
            <item>by referencing its URI within some other datatype library.</item>
          </list>
          The TEI defines a number of datatypes, each with an identifier beginning
          <code>teidata.</code>
          , which are used in preference to the datatypes available natively from a
          target schema such as RELAX NG or W3C Schema since the facilities provided by different
          schema
          languages vary so widely. The TEI datatypes available are described in section
          <ptr target="#DTYPES"/>
          above. Note that each is, of necessity, mapped eventually to an externally defined
          datatype such
          as W3C Schema's
          <ident>text</ident>
          or
          <ident>name</ident>
          , possibly combined to give more
          expressivity, or constrained to a particular defined usage.
        </p>
        <p>
          It is possible to reference a W3C schema datatype directly using
          <att>name</att>
          . In this case, 
          the child
          <gi>dataFacet</gi>
          can be used instead of
          <att>restriction</att>
          to set W3C schema compliant 
          restrictions on the datatype. A
          <gi>dataFacet</gi>
          is particularly useful for restrictions that can be difficult to impose and to read as a 
          regular expression pattern.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-wq"
            source="#UND">
            <dataRef name="decimal">
              <dataFacet
                name="maxInclusive"
                value="360.0"/>
              <dataFacet
                name="minInclusive"
                value="-360.0"/>
            </dataRef>
          </egXML>
          Note that restrictions are either expressed with
          <att>restriction</att>
          or
          <gi>dataFacet</gi>
          , never both.
        </p>
        <p>
          A datatype may be used to constrain the textual content of
        an element, rather than the value of an attribute. But because
        they are intended for use in defining ranges of attribute
        values, datatypes may not contain elements or attributes.
        </p>
        <p>
          The attributes
          <att>minOccurs</att>
          and
          <att>maxOccurs</att>
          are available for the case where an
        attribute may take more than one value of the type
        specified. For example, the
          <att>columns</att>
          attribute of
        the
          <gi>layout</gi>
          element can have one or two non-negative
        integers as its value:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TD-datatypes-egXML-vm">
            <attDef ident="columns">
              <gloss
                xml:lang="en"
                versionDate="2007-06-12">
                columns
              </gloss>
              <desc
                xml:lang="en"
                versionDate="2005-01-14">
                specifies the number of columns per page
              </desc>
              <datatype
                maxOccurs="2"
                minOccurs="1">
                <dataRef key="teidata.count"/>
              </datatype>
              <remarks
                xml:lang="en"
                versionDate="2017-07-09">
                <p>
                  If a single number is given, all pages referenced
                have this number of columns. If two numbers are given,
                the number of columns per page varies between the
                values supplied. Where
                  <att>columns</att>
                  is omitted
                the number is assumed to be
                  <val>1</val>
                  .
                </p>
              </remarks>
            </attDef>
          </egXML>
          indicating that the
          <att>target</att>
          attribute may take any number of values, each being of the
          same datatype, namely the TEI data specification
          <ident>teidata.pointer</ident>
          . As is usual in XML,
          multiple values for a single attribute are separated by one or more white space
          characters. Hence,
          values such as
          <code>#a #b #c</code>
          or
          <code><![CDATA[http://example.org
            http://www.tei-c.org/index.xml]]></code>
          may be supplied.
          <!-- add discussion of string vs multiple tokens? -->
        </p>
      </div>
      <div
        xml:id="TDATTvs"
        type="div4">
        <head>Value Specification</head>
        <p>
          The
          <gi>valDesc</gi>
          element may be used to describe constraints on data content in an informal
          way: for example
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-hn">
            <valDesc>
              must point to another
              <gi>align</gi>
              element logically preceding this one.
            </valDesc>
          </egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-yt">
            <valDesc>
              Values should be Library of Congress
              subject headings.
            </valDesc>
          </egXML>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-dn">
            <valDesc>
              A bookseller's surname, taken from the list
              in
              <title>Pollard and Redgrave</title>
            </valDesc>
          </egXML>
        </p>
        <p>
          Constraints expressed in this way are purely documentary; to enforce them, the
          <gi>constraintSpec</gi>
          element described in section
          <ptr target="#TDTAGCONS"/>
          must be used. For
          example, to specify that an imaginary attribute
          <att scheme="imaginary">ageAtDeath</att>
          must take
          positive integer values less than 150, the datatype
          <ident type="datatype">teidata.numeric</ident>
          might be used in combination with a
          <gi>constraintSpec</gi>
          such as the following:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-ua">
            <attDef ident="ageAtDeath">
              <desc>age in years at death</desc>
              <datatype>
                <dataRef key="teidata.count"/>
              </datatype>
              <constraintSpec
                ident="lessThan150"
                scheme="schematron">
                <constraint>
                  <sch:rule context="@ageAtDeath">
                    <sch:assert test=". le 150">
                      Age at death must be an integer less than 150.
                    </sch:assert>
                  </sch:rule>
                </constraint>
              </constraintSpec>
            </attDef>
          </egXML>
        </p>
        <p>
          The elements
          <gi>altIdent</gi>
          ,
          <gi>equiv</gi>
          ,
          <gi>gloss</gi>
          and
          <gi>desc</gi>
          may all be used in
          the same way as they are elsewhere to describe fully the meaning of a coded value, as in
          the
          following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-do">
            <valItem ident="dub">
              <altIdent xml:lang="fr">dou</altIdent>
              <equiv name="unknown"/>
              <gloss>dubious</gloss>
              <desc>used when the application of this element is doubtful or uncertain</desc>
            </valItem>
          </egXML>
        </p>
        <p>
          Where all the possible values for an attribute can be enumerated, the datatype
          <ident>teidata.enumerated</ident>
          should be used, together with a
          <gi>valList</gi>
          element
          specifying the values and their significance, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-iy">
            <valList type="closed">
              <valItem ident="req">
                <gloss>required</gloss>
              </valItem>
              <valItem ident="rec">
                <gloss>recommended</gloss>
              </valItem>
              <valItem ident="opt">
                <gloss>optional</gloss>
              </valItem>
            </valList>
          </egXML>
          Note the use of the
          <gi>gloss</gi>
          element here to explain the otherwise less than obvious meaning
          of the codes used for these values. Since this value list specifies that it is of type
          <val>closed</val>
          , only the values enumerated are legal, and an ODD processor will typically
          enforce these constraints in the schema fragment generated.
        </p>
        <p>
          The
          <gi>valList</gi>
          element can also be used to provide illustrative examples of the kinds of
          values expected without listing all of them. In such cases the
          <att>type</att>
          attribute will have
          the value
          <val>open</val>
          , as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDATTvs-egXML-bx">
            <attDef
              ident="type"
              usage="opt">
              <desc
                xml:lang="en"
                versionDate="2005-01-14">
                characterizes the movement, for example as an
                entrance or exit.
              </desc>
              <desc
                xml:lang="ko"
                versionDate="2007-12-20">
                예를 들어 입장 또는 퇴장과 같은, 이동의 특성을 기술한다.
              </desc>
              <datatype>
                <dataRef key="teidata.enumerated"/>
              </datatype>
              <valList type="open">
                <valItem ident="entrance">
                  <desc
                    xml:lang="en"
                    versionDate="2007-06-27">
                    character is entering the stage.
                  </desc>
                  <desc
                    xml:lang="ko"
                    versionDate="2007-12-20">
                    등장인물이 무대에 등장하고 있다.
                  </desc>
                </valItem>
                <valItem ident="exit">
                  <desc
                    xml:lang="en"
                    versionDate="2007-06-27">
                    character is exiting the stage.
                  </desc>
                  <desc
                    xml:lang="ko"
                    versionDate="2007-12-20">
                    등장인물이 무대에서 퇴장하고 있다.
                  </desc>
                </valItem>
                <valItem ident="onStage">
                  <desc
                    xml:lang="en"
                    versionDate="2007-07-04">
                    character moves on stage
                  </desc>
                  <desc
                    xml:lang="ko"
                    versionDate="2007-12-20">
                    등장인물이 무대에서 이동한다.
                  </desc>
                </valItem>
              </valList>
            </attDef>
          </egXML>
          The datatype will be
          <ident type="datatype">teidata.enumerated</ident>
          in either case.
        </p>
        <p>
          The
          <gi>valList</gi>
          or
          <gi>dataRef</gi>
          elements may also be used (as a child of the
          <gi>content</gi>
          element) to put constraints on the permitted content of an element, as noted at
          <ptr target="#TDTAGCONT"/>
          . This use is not however supported by all schema languages, and is
          therefore not recommended if support for non-RELAX NG systems is a consideration.
        </p>
      </div>
      <!-- removed this section since it adds little to the existing examples, and we are likely to change list/@type values in the near future. removed discussion of alternated attributes also since it would be better done in pure ODD -->
      <!-- div type="div4" xml:id="TDATTex"><head>Examples</head>
<p>The following <gi>attList</gi> demonstrates some of the
possibilities; for more detailed examples, consult the tagged version of
the reference material in these Guidelines.

<egXML xmlns="http://www.tei-c.org/ns/Examples"><attList>
    <attDef ident="type">
      <desc>describes the form of the list.</desc>
      <datatype><rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/></datatype>
      <defaultVal>simple</defaultVal>
      <valList type="semi">
        <valItem ident="ordered">
          <desc>list items are numbered or lettered. </desc>
        </valItem>
        <valItem ident="bulleted">
          <desc>list items are marked with a bullet or other 
                 typographic device. </desc>
        </valItem>
        <valItem ident="simple">
          <desc>list items are not numbered or bulleted.</desc>
        </valItem>
        <valItem ident="gloss">
          <desc>each list item glosses some term or
            concept, which is given by a label element preceding
           the list item.</desc>
        </valItem>
      </valList>
      <remarks>
        <p>The formal syntax of the element declarations allows
        <gi>label</gi> tags to be omitted from lists tagged <tag>list
        type="gloss"</tag>; this is however a semantic error.</p>
      </remarks>
    </attDef>
  </attList> </egXML>
 </p>
<p>In the following example, the <att>org</att> attribute is used to
indicate that instances of the element concerned may bear either a
<att scheme="imaginary">bar</att> attribute or a <att
scheme="imaginary">baz</att> attribute, but not both. The <att
scheme="imaginary">bax</att> attribute is always available: <egXML xml:lang="und"
xmlns="http://www.tei-c.org/ns/Examples"><attList>
<attDef ident="bax">
  <datatype>
    <rng:text/>
  </datatype>
 
</attDef>
<attList org="choice">
<attDef ident="bar">
  <datatype>
    <rng:text/>
  </datatype>

</attDef>
<attDef ident="baz">
  <datatype>
    <rng:text/>
  </datatype>
  
</attDef>
</attList>  
</attList>
</egXML>
</p>
</div-->
    </div>
    <div xml:id="TDPM">
      <head>Processing Models</head>
      <p>
        As far as possible, the TEI defines elements and their attributes in a way which is entirely
        independent of their subsequent processing, since its intention is to maximize the
        reusability of
        encoded documents and their use in multiple contexts. Nevertheless, it can be very useful to
        specify
        one or more possible models for such processing, both to clarify the intentions of the
        encoder, and to
        provide default behaviours for a software engineer to implement when documents conforming to
        a
        particular TEI customization are processed. To that end, the following elements may be used
        to
        document one or more
        <term>processing models</term>
        for a given element.
        <specList>
          <specDesc key="model"/>
          <specDesc key="modelGrp"/>
          <specDesc key="modelSequence"/>
        </specList>
      </p>
      <p>
        One or more of these elements may appear directly within an element specification to define
        the
        processing anticipated for that element, more specifically how it should be processed to
        produce the
        kind of output indicated by the
        <att>output</att>
        attribute. Where multiple such elements appear
        directly within an
        <gi>elementSpec</gi>
        , they are understood to document mutually exclusive processing
        models, possibly for different outputs or applicable in different
        contexts. Alternatively, the
        <gi>modelGrp</gi>
        element may be used to group alternative
        <gi>model</gi>
        elements intended for a
        single kind of output. The
        <gi>modelSequence</gi>
        element is provided for the case where a sequence of
        models is to be processed, functioning as a single unit.
      </p>
      <p>
        A processing model suggests how a given element may be transformed to produce one or more
        outputs.
        The model is expressed in terms of
        <term>behaviours</term>
        and
        <term>parameters</term>
        , using
        high-level formatting concepts familiar to software engineers and web designers, such as
        <soCalled>block</soCalled>
        or
        <soCalled>inline</soCalled>
        . As such, it has a different purpose from
        existing TEI mechanisms for documenting the appearance of source materials, such as the
        global
        attributes
        <att>rend</att>
        ,
        <att>rendition</att>
        and
        <att>style</att>
        , described in sections
        <ptr target="#HD57-1"/>
        and
        <ptr target="#COHQW"/>
        . It does not necessarily describe anything present in
        the original source, nor does it necessarily represent its original structure or
        semantics. A
        processing model is a template description, which may be used to simplify the task of
        producing or
        customizing the stylesheets needed by a formatting engine or any other form of processor.
      </p>
      <div
        xml:id="TDPMPM"
        type="div3">
        <head>The TEI processing model</head>
        <p>
          The
          <gi>model</gi>
          element is used to document the processing model intended for a particular
          element in an abstract manner, independently of its implementation in whatever processing
          language
          is chosen. This is achieved by means of the following attributes and elements:
          <specList>
            <specDesc
              atts="predicate behaviour output useSourceRendition cssClass"
              key="model"/>
            <specDesc
              atts="scope"
              key="outputRendition"/>
          </specList>
          The mandatory
          <att>behaviour</att>
          attribute defines in broad terms how an element
          should be processed, for example as a block or as an inline element. The optional
          <att>predicate</att>
          attribute may be used to specify a subset of contexts in which this model
          should be applicable: for example, an element might be treated as a block element in some
          contexts,
          but not in others. The
          <att>output</att>
          attribute supplies a name for the output for which this
          model is intended, for example for screen display, for a printed reading copy, for a
          scholarly
          publication, etc. The way in which an element should be rendered is declared independently
          of its
          behaviour, using either the attribute
          <att>useSourceRendition</att>
          or the element
          <gi>outputRendition</gi>
          . These Guidelines recommend that
          <gi>outputRendition</gi>
          be expressed
          using the W3C Cascading Stylesheet Language (CSS), but other possibilities are not
          excluded. The
          particular language used may be documented by means of the
          <gi>styleDefDecl</gi>
          element described
          in
          <ptr target="#HD57-1a"/>
          .
          <!-- version? reference ? -->
        </p>
      </div>
      <div
        xml:id="TDPMOR"
        type="div3">
        <head>Output Rendition</head>
        <p>
          Here is a simple example of a processing model which might be included in the
          specification for an
          element such as
          <gi>hi</gi>
          or
          <gi>foreign</gi>
          . The intent is that these elements should be
          presented inline using an italic font.
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-xq">
            <model behaviour="inline">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
          If the
          <gi>rendition</gi>
          element, or the attributes
          <att>style</att>
          ,
          <att>rend</att>
          , or
          <att>rendition</att>
          have already been used in the source document to indicate elements that were
          originally rendered in italic, and we wish simply to follow this in our processing, then
          there is no
          need to include an
          <gi>outputRendition</gi>
          element, and the attribute
          <att>useSourceRendition</att>
          could be used as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-su"
            source="#UND">
            <model
              behaviour="inline"
              useSourceRendition="true"/>
          </egXML>
          Any rendition information present in the source document will be ignored unless the
          <att>useSourceRendition</att>
          attribute has the value
          <val>true</val>
          . If that is the case, then
          such information will be combined with any rendition information supplied by the
          <gi>outputRendition</gi>
          element. For example, using CSS, an element which appears in the source
          as follows
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-zu">
            <hi style="font-weight:bold;">this is in bold</hi>
          </egXML>
          would appear in bold and italic if processed by the following model
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMOR-egXML-tr">
            <model
              behaviour="inline"
              useSourceRendition="true">
              <outputRendition>font-style: italic;</outputRendition>
            </model>
          </egXML>
        </p>
      </div>
      <div
        xml:id="TDPMCC"
        type="div3">
        <head>CSS Class</head>
        <p>
          In a typical workflow processing TEI documents for display on the web, a system designer
          will often
          wish to use an externally defined CSS stylesheet. The
          <att>cssClass</att>
          attribute simplifies the
          task of maintaining compatibility amongst the possibly many applications using such a
          stylesheet and
          also enables a TEI application to specify the names of classes to be used for particular
          processing
          models. For example, supposing that the associated CSS stylesheet includes a CSS class
          called
          <ident>labeled-list</ident>
          , the following processing model might be used to request it be used
          for
          <gi>list</gi>
          elements containing a child
          <gi>label</gi>
          element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-pr"
            source="#UND">
            <elementSpec
              ident="list"
              mode="change">
              <model
                behaviour="list"
                cssClass="labeled-list"
                predicate="label">
                <!-- ... -->
              </model>
            </elementSpec>
          </egXML>
        </p>
        <p>
          In the following example, a table will be formatted using renditional information provided
          in the
          source if that is available, or by an external stylesheet, using one of the CSS classes
          specified,
          if it is not:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMCC-egXML-zu"
            source="#UND">
            <elementSpec
              ident="table"
              mode="change">
              <!-- Preserve original rendition for tables which contain @rendition hints -->
              <model
                behaviour="table"
                predicate=".//row/@rendition or .//cell/@rendition"
                useSourceRendition="true"/>
              <!-- Use bootstrap for default table styling -->
              <model
                behaviour="table"
                cssClass="table table-hover table-bordered"
                useSourceRendition="true"/>
            </elementSpec>
          </egXML>
        </p>
        <p>
          As discussed further below, the input data available to a processing model is by default
          the
          content of the element being processed, together with its child nodes.
        </p>
        <!--  <p> From a workflow point of view, a web designer would usually prepare external CSS to
          style HTML output. To provide means to specify persistent class names that can be reused
          across models and for both static and dynamic content in a consistent way, a
            <att>cssClass</att> attribute is available on a <gi>model</gi>. Value passed via
            <att>cssClass</att> should contain a name, or multiple names, of CSS classes to be
          passed through to the output. It is understood that definitions for these class names will
          be provided in an external stylesheet.-->
        <!-- Just imagine you have to tell your designer to adjust all his neatly organised stuff to the arbitrary, non-telling class names produced by the PM.
          to specify persistent and human/designer-friendly class names to be passed through to the output
          the intention that designer can specify necessary styling in static css
          Also, in a real-world app you'll have a mix of static and dynamic content, and you want to reuse your classes for both in a consistent way.
           -->
        <!-- Here is an example of a processing model for table elements using <att>cssClass</att>. The
          intent is that if there are informations on source formatting preserved in
            <att>rendition</att> attributes on table rows or cells, these should be applied, but
          otherwise classes from Bootstrap framework should be used to provide pretty formatting for
          tables. <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec mode="change" ident="table">
              <!-\- Preserve original rendition for tables which contain @rendition hints -\->
              <model predicate=".//row/@rendition or .//cell/@rendition" behaviour="table"
                useSourceRendition="true"/>
              <!-\- Use bootstrap for default table styling -\->
              <model behaviour="table" useSourceRendition="true"
                cssClass="table table-hover table-bordered"/>
            </elementSpec>
          </egXML>
        </p>-->
      </div>
      <div
        xml:id="TDPMMC"
        type="div3">
        <head>Model Contexts and Outputs</head>
        <p>
          Sometimes different processing models are required for the same element in different
          contexts. For
          example, we may wish to process the
          <gi>quote</gi>
          element as an inline italic element when it
          appears inside a
          <gi>p</gi>
          element, but as an indented block when it appears elsewhere. To achieve
          this, we need to change the specification for the
          <gi>quote</gi>
          element to include two
          <gi>model</gi>
          elements as follows:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-aq">
            <elementSpec
              ident="quote"
              mode="change">
              <model
                behaviour="inline"
                predicate="ancestor::p">
                <outputRendition>font-style: italic;</outputRendition>
              </model>
              <model behaviour="block">
                <outputRendition>left-margin: 2em;</outputRendition>
              </model>
            </elementSpec>
          </egXML>
          As noted above, these two models are mutually exclusive. The first processing model will
          be used
          only for
          <gi>quote</gi>
          elements which match the XPath expression given as value for the
          <att>predicate</att>
          attribute. All other element occurrences will use the second processing
          model.
        </p>
        <p>
          When, as here, multiple behaviours are required for the same element, it will often be the
          case
          that the appropriate processing will depend on the context. It may however be the case
          that the
          choice of an appropriate model will be made on the basis of the intended output. For
          example, we
          might wish to define quite different behaviours when a document is to be displayed on a
          mobile
          device and when it is to be displayed on a desktop screen. Different behaviours again
          might be
          specified for a print version intended for the general reader, and for a print version
          aimed at the
          technical specialist.
        </p>
        <p>
          The
          <gi>modelGrp</gi>
          element can be used to group together all the processing models which have in
          common a particular intended output, as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMC-egXML-cj">
            <modelGrp output="mobile">
              <model
                behaviour="inline"
                predicate="@rend='inline'">
                <outputRendition>font-size: 7pt;</outputRendition>
              </model>
              <model
                behaviour="block"
                predicate="@rend='block'">
                <outputRendition>text-color: red;</outputRendition>
              </model>
            </modelGrp>
            <modelGrp output="print">
              <model
                behaviour="inline"
                predicate="@rend='inline'">
                <outputRendition>font-size: 12pt;</outputRendition>
              </model>
              <model
                behaviour="block"
                predicate="@rend='block'"
                useSourceRendition="true">
                <outputRendition>text-align: center;</outputRendition>
              </model>
            </modelGrp>
          </egXML>
        </p>
      </div>
      <div
        xml:id="TDPMMB"
        type="div3">
        <head>Behaviours and their parameters</head>
        <p>
          In the examples above we have used without explanation or definition two simple
          <term>behaviours</term>
          :
          <ident>inline</ident>
          and
          <ident>block</ident>
          , but many other behaviours
          are possible. A list of recommended behaviour names forms part of the specification for
          the element
          <gi>model</gi>
          . A processing model can specify any named behaviour, some of which have additional
          <term>parameters</term>
          . The
          <ident>parameters</ident>
          of a
          <ident>behaviour</ident>
          resemble the
          arguments of a function in many programming languages: they provide names which can be
          used to
          distinguish particular parts of the input data available to the process used to implement
          the
          behaviour in question.
        </p>
        <p>
          The following elements are used to represent and to define parameters:
          <specList>
            <specDesc
              atts="name"
              key="param"/>
            <specDesc key="paramList"/>
            <specDesc key="paramSpec"/>
          </specList>
        </p>
        <p>
          By default, a processor implementing the TEI processing model for a particular element has
          available to it as input data the content of the element itself, and all of its
          children. One or
          more
          <gi>param</gi>
          elements may be supplied within a
          <gi>model</gi>
          element to specify
          <term>parameters</term>
          which modify this, either by selecting particular parts of the default
          input data, or by selecting data which would not otherwise be available. In either
          case, the value
          supplied for the parameter is given as an XPath expression, evaluated with respect to the
          element
          node being processed. An arbitrary name (defined in the corresponding
          <gi>paramSpec</gi>
          ) is also
          supplied to a processor to identify each parameter.
        </p>
        <p>
          For example, an element such as the TEI
          <gi>ref</gi>
          element will probably be associated with a
          processing model which treats it as a hyperlink. But a hyperlink (in most
          implementations) often has
          two associated pieces of information: the address indicated, and some textual content
          serving to
          label the link . In HTML, the former is provided as value of the
          <att scheme="HTML">href</att>
          element, and the latter by the content of an
          <gi scheme="HTML">a</gi>
          element. In the following
          processing model we define a behaviour called
          <ident>link</ident>
          , which will use whatever is
          indicated by the parameter called
          <ident>uri</ident>
          <!--, and the latter by a parameter
          called <ident>content</ident>, both of which are -->
          to provide the former, while the latter is provided by the content of the
          <gi>ref</gi>
          element itself:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-uz"
            source="#UND">
            <elementSpec
              ident="ref"
              mode="add">
              <model behaviour="link">
                <param
                  name="uri"
                  value="@target"/>
                <param
                  name="content"
                  value="."/>
              </model>
            </elementSpec>
          </egXML>
          The
          <att>value</att>
          attribute of a
          <gi>param</gi>
          element supplies an XPath expression that
          indicates where the required value may be found. The context for this XPath is the element
          which is
          being processed; hence in this example, the
          <ident>uri</ident>
          parameter takes the value of the
          <att>target</att>
          attribute on the
          <gi>ref</gi>
          element being processed. The
          <ident>content</ident>
          parameter indicates that the content of that
          <gi>ref</gi>
          element should be provided as its value. (This parameter is not
          strictly necessary, since by default the whole content of the element being processed is
          always available to a processor, but
          supplying it in this way makes the procedure more explicit).
        </p>
        <p>
          All the parameters available for a given behaviour are defined as a part of the definition
          of the
          behaviour itself, as further discussed in section
          <ptr target="#TDPMDEF"/>
          below.
        </p>
        <p>
          As a further example, the TEI
          <gi>choice</gi>
          element requires a different behaviour for which the
          name
          <ident>alternate</ident>
          is proposed as in the following example:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-kh"
            source="#UND">
            <elementSpec
              ident="choice"
              mode="change">
              <model
                behaviour="alternate"
                predicate="sic and corr">
                <param
                  name="default"
                  value="corr"/>
                <param
                  name="alternate"
                  value="sic"/>
              </model>
            </elementSpec>
          </egXML>
          The processing model shown here will be selected for processing a
          <gi>choice</gi>
          element which has both
          <gi>sic</gi>
          and
          <gi>corr</gi>
          child elements.
          The names
          <ident>default</ident>
          and
          <ident>alternate</ident>
          here are provided for convenience.
          The
          <ident>default</ident>
          parameter provides the value of the child
          <gi>corr</gi>
          element, and the
          <ident>alternate</ident>
          parameter will provide that of the child
          <gi>sic</gi>
          elements. If neither
          <gi>param</gi>
          element was supplied, both elements would
            still be available to an application, but the application would need to distinguish them
          for itself.
        </p>
        <p>
          A
          <gi>choice</gi>
          element might contain multiple corrections, each with differing values for their
          <att>cert</att>
          attribute. In the following processing model, we will accept as value of the
          <ident>default</ident>
          attribute only
            those child
          <gi>corr</gi>
          elements which have a value
          <val>high</val>
          for that attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-db"
            source="#UND">
            <elementSpec
              ident="choice"
              mode="change">
              <model
                behaviour="alternate"
                predicate="sic and corr">
                <param
                  name="default"
                  value="corr[@cert='high']"/>
                <param
                  name="alternate"
                  value="sic"/>
              </model>
            </elementSpec>
          </egXML>
        </p>
        <p>
          A
          <gi>choice</gi>
          element might contain several different pairs of alternate elements (
          <gi>abbr</gi>
          and
          <gi>expan</gi>
          ,
          <gi>orig</gi>
          and
          <gi>reg</gi>
          , etc.) We might wish to group together a set of
          processing models for these, for example to determine which of the possible alternatives
          is
          displayed by default whenever a
          <gi>choice</gi>
          element is processed for output to the web:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMB-egXML-it"
            source="#UND">
            <elementSpec
              ident="choice"
              mode="change">
              <modelGrp output="web">
                <model
                  behaviour="alternate"
                  predicate="sic and corr">
                  <param
                    name="default"
                    value="corr[@cert='high']"/>
                  <param
                    name="alternate"
                    value="sic"/>
                </model>
                <model
                  behaviour="alternate"
                  predicate="abbr and expan">
                  <param
                    name="default"
                    value="expan[1]"/>
                  <param
                    name="alternate"
                    value="abbr"/>
                </model>
                <model
                  behaviour="alternate"
                  predicate="orig and reg">
                  <param
                    name="default"
                    value="reg"/>
                  <param
                    name="alternate"
                    value="orig"/>
                </model>
              </modelGrp>
            </elementSpec>
          </egXML>
        </p>
        <p>
          If nothing matches the XPath defining the value of a particular parameter (e.g. if in the
          above
          example there is no correction with
          <att>cert</att>
          =
          <val>high</val>
          ) then the
          <ident>default</ident>
          parameter has no value. It is left to implementors to determine how null-valued parameters
          should be
          processed.
        </p>
      </div>
      <div
        xml:id="TDPMOU"
        type="div3">
        <head>Outputs</head>
        <p>
          As noted above, the
          <att>output</att>
          attribute is used to associate particular processing models
          with a specific type of output. The following example documents a range of processing
          intentions for
          the
          <gi>date</gi>
          element, intended to cope with at least the following three situations:
        </p>
        <list rend="numbered">
          <item>there is text inside the element, and the output is print;</item>
          <item>
            there is no text inside the element but there is a
            <att>when</att>
            attribute, and the output
            is print;
          </item>
          <item>
            there is a
            <att>when</att>
            attribute, there is text inside the element, and the output is
            web
          </item>
        </list>
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDPMOU-egXML-pf"
          source="#UND">
          <elementSpec
            ident="date"
            mode="change">
            <modelGrp output="print">
              <model
                behaviour="inline"
                predicate="text()"/>
              <model
                behaviour="inline"
                predicate="@when and not(text())">
                <param
                  name="content"
                  value="@when"/>
              </model>
            </modelGrp>
            <model
              behaviour="alternate"
              output="web"
              predicate="@when">
              <param
                name="default"
                value="."/>
              <param
                name="alternate"
                value="@when"/>
            </model>
          </elementSpec>
        </egXML>
        <p>
          For output to print we supply two processing models, one for the simplest case where the
          content of
          the
          <gi>date</gi>
          is to be treated as an inline element, and the other for the case where there is
          no content and the value of the
          <att>when</att>
          attribute is to be used in its place. This is
          specified by a parameter, called
          <ident>content</ident>
          in this example. For output to web, we use
          the
          <ident>alternate</ident>
          behaviour discussed in the previous section to indicate that by default
          the content of the element will be used, while retaining access to the value of the
          <att>when</att>
          attribute, this time via a parameter called
          <ident>alternate</ident>
          .
        </p>
      </div>
      <div xml:id="TDPMMS">
        <head>Model sequence</head>
        <p>
          As well as being combined to form model groups, several models may be combined to form a
          <term>model sequence</term>
          . All of the individual components of a model sequence are understood
          to be applied, rather than considered to be mutually exclusive alternatives. For
          example, we might
          wish to define two different behaviours for a
          <gi>note</gi>
          element: the inline behaviour should be
          used to display the value of the note number (given by its
          <att>n</att>
          attribute), while a
          different behaviour (here called
          <ident>footnote</ident>
          ) should be used to display the content of
          the element at a specified place, given by the parameter
          <ident>place</ident>
          . Because both of these
          actions are required, the two models are grouped by a
          <gi>modelSequence</gi>
          element:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMMS-egXML-ym"
            source="#UND">
            <elementSpec
              ident="note"
              mode="change">
              <modelSequence output="print">
                <model behaviour="inline">
                  <param
                    name="content"
                    value="@n"/>
                </model>
                <model behaviour="footnote">
                  <param
                    name="place"
                    value="'foot'"/>
                </model>
              </modelSequence>
            </elementSpec>
          </egXML>
        </p>
        <p>
          The value of the parameter called
          <ident>place</ident>
          above is an XPath expression supplying an
          arbitrary string (
          <q>foot</q>
          ), which is therefore quoted. It is left to implementors to validate or
          constrain the possible values for such expressions.
        </p>
      </div>
      <!-- another example would be nice -->
      <div xml:id="TDPMDEF">
        <head>Defining a processing model</head>
        <p>
          The processing model for an element is defined using some combination of
          <gi>model</gi>
          ,
          <gi>modelSequence</gi>
          , or
          <gi>modelGrp</gi>
          elements within the
          <gi>elementSpec</gi>
          element containing its specification.
          The processing to be carried out is defined by means of the behaviour specified for each
          <gi>model</gi>
          element, possibly supplying specified values for a number of named parameters. The
          parameters available for a given behaviour are specified using a number of
          <gi>param</gi>
          elements
          grouped together in a
          <gi>paramList</gi>
          element. This
          <gi>paramList</gi>
          is supplied within the
          <gi>valItem</gi>
          used to document and name the behaviour. Here for example is the
          <gi>valItem</gi>
          which defines the
          <ident>link</ident>
          behaviour presented above:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-jc">
            <valItem ident="link">
              <desc>create a hyperlink</desc>
              <paramList>
                <paramSpec ident="content">
                  <desc>supplies the location of some content describing the link</desc>
                </paramSpec>
                <paramSpec ident="uri">
                  <desc>supplies the location of the intended hyperlink</desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>
          Similarly the
          <gi>valItem</gi>
          which defines the behaviour named
          <ident>alternate</ident>
          includes specifications for two
          parameters: one also called
          <ident>alternate</ident>
          and the other called
          <ident>default</ident>
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMDEF-egXML-uc">
            <valItem ident="alternate">
              <desc
                xml:lang="en"
                versionDate="2015-08-21">
                support display of alternative visualisations, for
                example by displaying the preferred content, by displaying both in parallel, or by
                toggling
                between the two.
              </desc>
              <paramList>
                <paramSpec ident="default">
                  <desc
                    xml:lang="en"
                    versionDate="2015-08-21">
                    supplies the location of the preferred
                    content
                  </desc>
                </paramSpec>
                <paramSpec ident="alternate">
                  <desc
                    xml:lang="en"
                    versionDate="2015-08-21">
                    supplies the location of the alternative
                    content
                  </desc>
                </paramSpec>
              </paramList>
            </valItem>
          </egXML>
        </p>
        <p>
          The suggested behaviours provided by the
          <gi>model</gi>
          element are informally defined using
          commonly understood terminology, but specific details of how they should be implemented
          are left to
          the implementor. Such decisions may vary greatly depending on the kind of processing
          environment,
          the kind of output envisaged, etc. The intention is to reduce as far as possible any
          requirement for
          the implementor to be aware of TEI-specific rules, and to maximize the ability of the ODD
          to express
          processing intentions without fully specifying an implementation.
        </p>
      </div>
      <div
        xml:id="TDPMIP"
        type="div3">
        <head>Implementation of Processing Models</head>
        <p>
          As elsewhere in these Guidelines, the recommendations of this section are intended to be
          implementation-agnostic, not favouring any particular implementation method or
          technology. An
          implementor may choose, for example, whether to pre-process processing model
          specifications into a
          free standing
          <soCalled>pipeline</soCalled>
          , or to extract and process them dynamically during
          document processing. However, although implementors are generally free to interpret the
          processing
          model documentation according to their own requirements, some general assumptions underlie
          the
          recommendations made here:
          <list>
            <item>
              If a
              <gi>model</gi>
              element has no child
              <gi>param</gi>
              elements, the action specified by
              its behaviour should be applied to the whole element node concerned, including its
              child nodes
              of whatever type. If that behaviour requires distinguishing particular parts of the
              input, an
              implementation may choose either to make those distinctions itself, or to raise an
              error.
            </item>
            <item>
              If a
              <gi>model</gi>
              element has no
              <att>predicate</att>
              or
              <att>output</att>
              attribute then
              it is assumed to apply to all instances of the element defined in its parent
              <gi>elementSpec</gi>
              for all outputs. Otherwise its applicability depends on these
              attributes.
            </item>
            <item>
              Only one of the
              <gi>model</gi>
              s is to be applied for a particular instance of the element, except when they appear
              within a
              <gi>modelSequence</gi>
            </item>
            <item>
              A
              <soCalled>matching</soCalled>
              model is one where the element to be processed satisfies the XPath in the
              <att>predicate</att>
              attribute of the
              <gi>model</gi>
              or
              <gi>modelSequence</gi>
              and the current 
              output method matches the method specified in the
              <att>output</att>
              attribute of the
              <gi>model</gi>
              ,
              <gi>modelSequence</gi>
              , or a containing
              <gi>modelGrp</gi>
              . A
              <gi>model</gi>
              or
              <gi>modelSequence</gi>
              without a
              <att>predicate</att>
              always matches the element to be processed. A
              <gi>model</gi>
              ,
              <gi>modelGrp</gi>
              , or
              <gi>modelSequence</gi>
              without an
              <att>output</att>
              attribute matches any output method.
            </item>
            <item>
              Processing Model implementations must execute only the first matching
              <gi>model</gi>
              or
              <gi>modelSequence</gi>
              in document order.
            </item>
            <item>
              If there are two or more
              <gi>model</gi>
              elements provided for an
              <gi>elementSpec</gi>
              but
              they have different
              <att>output</att>
              attributes then the implementation should choose the
              <gi>model</gi>
              appropriate to the desired output.
            </item>
            <item>
              If there are two or more
              <gi>model</gi>
              elements provided for an
              <gi>elementSpec</gi>
              but
              they have different
              <att>predicate</att>
              attributes then the implementation should choose the
              <gi>model</gi>
              whose
              <att>predicate</att>
              provides the most specific context (where
              <term>specific</term>
              is understood in the same way as in XSLT)
              <!-- need reference -->
            </item>
          </list>
          In the following example, which shows part of the element specification for the
          <gi>head</gi>
          element, there are two
          <gi>model</gi>
          elements, one with and one without a
          <att>predicate</att>
          attribute:
          <egXML
            xmlns="http://www.tei-c.org/ns/Examples"
            xml:id="TDPMIP-egXML-yn">
            <model
              behaviour="inline"
              predicate="parent::list">
              <desc
                xml:lang="en"
                versionDate="2015-03-02">
                Model for list headings
              </desc>
              <!-- ... -->
            </model>
            <model behaviour="heading">
              <desc
                xml:lang="en"
                versionDate="2016-03-02">
                Default model for all headings.
              </desc>
              <!-- ... -->
            </model>
          </egXML>
          In this example, an implementation should use the first processing model only for
          <gi>head</gi>
          elements with a
          <gi>list</gi>
          element as parent; for all other
          <gi>head</gi>
          elements, the second
          processing model should be used.
        </p>
        <!--<p> Where the models are only distinguished by the <att>output</att> attribute, then the
          taret form of output should determine which <gi>model</gi> element is applicable. In the
          case of truly ambiguous rules, the implemntation is left to decide how to process these.
          To be clear, two <gi>model</gi> elements inside an <gi>elementSpec</gi> for the
            <gi>head</gi> element with no distinguishing <att>output</att> or <att>predicate</att>
          attributes are not necessarily an error, though an implementation may decide to treat it
          as such.</p>
        <p>This lightly specified implementation model should be interpreted as broadly similar to
          the processing model for XSLT.</p>
-->
        <!-- deleted the foregoing since it repeats points already made-->
        <specGrp
          xml:id="TDSG6"
          n="Elements for documenting processing models">
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/model.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelSequence.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/modelGrp.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/outputRendition.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramList.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/paramSpec.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/param.xml"/>
          <include
            xmlns="http://www.w3.org/2001/XInclude"
            href="../../Specs/att.predicate.xml"/>
        </specGrp>
      </div>
    </div>
  </div>
  <div
    xml:id="TDCLA"
    type="div3">
    <head>Class Specifications</head>
    <p>
      The element
      <gi>classSpec</gi>
      is used to document either an
      <term>attribute class</term>
      or a
      <soCalled>model class</soCalled>
      , as defined in section
      <ptr target="#STEC"/>
      . A corresponding
      <gi>classRef</gi>
      element may be used to select a specific named class from those available.
      <specList>
        <specDesc
          atts="type "
          key="classSpec"/>
        <specDesc
          atts="expand"
          key="classRef"/>
        <specDesc
          atts="org"
          key="attList"/>
      </specList>
    </p>
    <p>
      A model class specification does not list all of its members. Instead, its members declare
      that they
      belong to it by means of a
      <gi>classes</gi>
      element contained within the relevant
      <gi>elementSpec</gi>
      .
      This will contain a
      <gi>memberOf</gi>
      element for each class of which the relevant element is a member,
      supplying the name of the relevant class. For example, the
      <gi>elementSpec</gi>
      for the element
      <gi>hi</gi>
      contains the following:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cb"
        xml:lang="und"
        source="#UND">
        <classes>
          <memberOf key="model.hiLike"/>
        </classes>
      </egXML>
      This indicates that the
      <gi>hi</gi>
      element is a member of the class with identifier
      <ident type="class">model.hiLike</ident>
      . The
      <gi>classSpec</gi>
      element that documents this class contains
      the following declarations:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-sy">
        <classSpec
          ident="model.hiLike"
          type="model">
          <desc>
            groups phrase-level elements related to highlighting that have no specific semantics
          </desc>
          <classes>
            <memberOf key="model.highlighted"/>
          </classes>
        </classSpec>
      </egXML>
      which indicate that the class
      <ident type="class">model.hiLike</ident>
      is actually a member (or
      subclass) of the class
      <ident type="class">model.highlighted</ident>
      .
    </p>
    <p>
      The function of a model class declaration is to provide another way of referring to a group of
      elements. It does not confer any other properties on the elements which constitute its
      membership.
    </p>
    <p>
      The attribute
      <att>type</att>
      is used to distinguish between
      <soCalled>model</soCalled>
      and
      <soCalled>attribute</soCalled>
      classes. In the case of attribute classes, the attributes provided by
      membership in the class are documented by an
      <gi>attList</gi>
      element contained within the
      <gi>classSpec</gi>
      . In the case of model classes, no further information is needed to define the class
      beyond its description, its identifier, and optionally any classes of which it is a member.
    </p>
    <p>
      When a model class is referenced in the content model of an element (i.e. by means of a
      <gi>classRef</gi>
      element within the
      <gi>content</gi>
      of an
      <gi>elementSpec</gi>
      ), its meaning will
      depend on the value of its
      <att>expand</att>
      attribute.
    </p>
    <p>
      If this attribute is not specified, the
      <gi>classRef</gi>
      is interpreted to mean an alternated list of
      all the current members of the class named. For example, suppose that the members of the class
      <ident type="class">model.hiLike</ident>
      are elements
      <gi>hi</gi>
      ,
      <gi scheme="imaginary">it</gi>
      , and
      <gi scheme="imaginary">bo</gi>
      . Then a content model such as
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-cr"
        xml:lang="und"
        source="#UND">
        <content>
          <classRef key="model.hiLike"/>
        </content>
      </egXML>
      would be equivalent to the explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-bz"
        xml:lang="und"
        source="#UND">
        <content>
          <alternate>
            <elementRef key="hi"/>
            <elementRef key="it"/>
            <elementRef key="bo"/>
          </alternate>
        </content>
      </egXML>
      (or, to use RELAX NG compact syntax,
      <code>( hi | it | bo )</code>
      ).
      However, a content model of
      <code><![CDATA[<classRef
      expand="sequence"/>]]></code>
      would be equivalent to the
      following explicit content model:
      <egXML
        xmlns="http://www.tei-c.org/ns/Examples"
        xml:id="TDCLA-egXML-zi"
        xml:lang="und"
        source="#UND">
        <content>
          <sequence>
            <elementRef key="hi"/>
            <elementRef key="it"/>
            <elementRef key="bo"/>
          </sequence>
        </content>
      </egXML>
      (or, in RELAX NG compact syntax,
      <code>( hi, it, bo )</code>
      ).
    </p>
    <!-- <p>The following suffixes, appended with an underscore, can be given to a class name when it is referenced in a
        content model: <list type="gloss">
          <label>alternation</label>
          <item>members of the class are alternatives</item>
          <label>sequence</label>
          <item>members of the class are to be provided in sequence</item>
          <label>sequenceOptional</label>
          <item>members of the class may be provided, in sequence, but are optional</item>
          <label>sequenceOptionalRepeatable</label>
          <item>members of the class may be provided one or more times, in sequence, but are optional</item>
          <label>sequenceRepeatable</label>
          <item>members of the class must be provided one or more times, in sequence</item>
        </list>
      </p>
      <p>Thus a reference to <ident type="class">model.hiLike_sequenceOptional</ident> in a content model would be
        equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:optional>
              <rng:ref name="hi"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="it"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="bo"/>
            </rng:optional>
          </rng:zeroOrMore></egXML> A reference to <ident type="class">model.hiLike_sequenceRepeatable</ident> would
        however be equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:oneOrMore>
              <rng:ref name="hi"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="it"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="bo"/>
            </rng:oneOrMore>
          </rng:zeroOrMore></egXML> and a reference to <ident type="class"
          >model.hiLike_sequenceOptionalRepeatable</ident> would be equivalent to: <egXML xml:lang="und"
          xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:zeroOrMore>
              <rng:ref name="hi"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="it"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="bo"/>
            </rng:zeroOrMore>
          </rng:zeroOrMore></egXML></p>
      <p>The <soCalled>sequence</soCalled> in which members of a class appear in a content model when one of the
        sequence options is used is that in which the elements are declared.</p>
      <p>In principle, all these possibilities are available to any element making reference to any class. The
          <gi>classSpec</gi> element defining the class may however limit the possibilities by means of its
          <att>generate</att> attribute, which can be used to say that this particular model may only be referenced in a
        content model with the suffixes it specifies. For example, if the <gi>classSpec</gi> for <ident type="class"
          >model.hiLike</ident> took the form <tag>classSpec ident="model.hiLike" generate="sequence
          sequenceOptional"</tag> then a content model referring to (say) <ident type="class"
          >model.hiLike_sequenceRepeatable</ident> would be regarded as invalid by an ODD processor.</p>-->
    <p>
      An attribute class (a
      <gi>classSpec</gi>
      of
      <att>type</att>
      <val>atts</val>
      ) contains an
      <gi>attList</gi>
      element which lists the attributes that all the members of
      that class inherit from it. For example, the class
      <ident type="class">att.interpLike</ident>
      defines a
      small set of attributes common to all elements which are members of that class: those
      attributes are
      listed by the
      <gi>attList</gi>
      element contained by the
      <gi>classSpec</gi>
      for
      <ident type="class">att.interpLike</ident>
      . When processing the documentation elements for elements which are members of
      that class, an ODD processor is required to extend the
      <gi>attList</gi>
      (or equivalent) for such
      elements to include any attributes defined by the
      <gi>classSpec</gi>
      elements concerned. There is a
      single global attribute class,
      <ident type="class">att.global</ident>
      , to which some modules contribute
      additional attributes when they are included in a schema.
    </p>
    <specGrp
      xml:id="TDSG5"
      n="Element specification elements">
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/content.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/att.repeatable.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/model.contentPart.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/sequence.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/alternate.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/interleave.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintDecl.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraint.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/constraintSpec.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attList.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attDef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/attRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/datatype.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataRef.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/dataFacet.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/defaultVal.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valDesc.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valItem.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/valList.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/textNode.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/anyElement.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="../../Specs/empty.xml"/>
    </specGrp>
  </div>
  <div
    xml:id="TDENT"
    type="div3">
    <head>Macro Specifications</head>
    <p>
      The
      <gi>macroSpec</gi>
      element is used to declare and document predefined strings or patterns not
      otherwise documented by the elements described in this section. A corresponding
      <gi>macroRef</gi>
      element may be used to select a specific named pattern from those available. Patterns are used
      as a
      shorthand chiefly to describe common content models and datatypes, but may be used for any
      purpose. The
      following elements are used to represent patterns:
      <specList>
        <specDesc key="macroSpec"/>
        <specDesc
          atts="key"
          key="macroRef"/>
      </specList>
    </p>
  </div>
  <div xml:id="TDB1">
    <head>Building a TEI Schema</head>
    <!-- this lot doesnt belong here -->
    <p>
      The specification elements, and some of their children, are all members of the
      <ident type="class">att.identified</ident>
      class, from which they inherit the following attributes:
      <specList>
        <specDesc
          atts="ident predeclare module"
          key="att.identified"/>
      </specList>
      This attribute class is a subclass of the
      <ident type="class">att.combinable</ident>
      class
      from which it (and some other elements) inherits the following attribute:
      <specList>
        <specDesc
          atts="mode"
          key="att.combinable"/>
      </specList>
      This attribute class, in turn, is a subclass of the
      <ident type="class">att.deprecated</ident>
      class, from which it inherits the following attribute:
      <specList>
        <specDesc
          atts="validUntil"
          key="att.deprecated"/>
      </specList>
      The
      <att>validUntil</att>
      attribute may be used to signal an intent to remove a construct
      from future versions of the schema being specified.
    </p>
    <xi:include href="../../Specs/att.combinable.xml"/>
    <xi:include href="../../Specs/att.identified.xml"/>
    <xi:include href="../../Specs/att.deprecated.xml"/>
    <p>
      The
      <gi>elementSpec</gi>
      ,
      <gi>attDef</gi>
      and
      <gi>schemaSpec</gi>
      specification elements also have an
      attribute which determines which namespace to which the object being created will belong. In
      the case of
      <gi>schemaSpec</gi>
      , this namespace is inherited by all the elements created in the schema, unless
      they have their own
      <att>ns</att>
      .
      <specList>
        <specDesc key="att.namespaceable"/>
      </specList>
    </p>
    <xi:include href="../../Specs/att.namespaceable.xml"/>
    <p>
      These attributes are used by an ODD processor to determine how declarations are to be combined
      to form
      a schema or DTD, as further discussed in this section.
    </p>
    <!-- end of this lot -->
    <div xml:id="TDbuild">
      <head>TEI customizations</head>
      <p>
        As noted above, a TEI schema is defined by a
        <gi>schemaSpec</gi>
        element containing an arbitrary
        mixture of explicit declarations for objects (i.e. elements, classes, patterns, or macro
        specifications) and references to other objects containing such
        declarations (i.e. references to
        specification groups, or to modules). A major purpose of this mechanism is to simplify the
        process of
        defining user customizations, by providing a formal method for the user to combine new
        declarations
        with existing ones, or to modify particular parts of existing declarations.
      </p>
      <p>
        In the simplest case, a user-defined schema might just combine all the declarations from two
        nominated modules:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-kf"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="core"/>
            <moduleRef key="linking"/>
          </schemaSpec>
        </egXML>
        An ODD processor, given such a document, should combine the declarations which belong to the
        named
        modules, and deliver the result as a schema of the requested type. It may also generate
        documentation
        for the elements declared by those modules. No source is specified for the modules, and the
        schema
        will therefore combine the declarations found in the most recent release version of the TEI
        Guidelines
        known to the ODD processor in use.
      </p>
      <p>
        The value specified for the
        <att>source</att>
        attribute, when it is supplied as a URL, specifies any
        convenient location from which the relevant ODD files may be obtained. For the current
        release of the
        TEI Guidelines, a URL in the form
        <code>http://www.tei-c.org/Vault/P5/x.y.z/xml/tei/odd/p5subset.xml</code>
        may be used, where
        <code>x.y.z</code>
        represents the P5 version number, e.g.
        <code>1.3.0</code>
        . Alternatively, if the
        ODD files are locally installed, it may be more convenient to supply a value such as
        <val>../ODDs/p5subset.xml"</val>
        .
        <!--Returning to the above example, 
<egXML xml:lang="und"
       xmlns="http://www.tei-c.org/ns/Examples"><schemaSpec
                                                    ident="example" source="http://www.tei-c.org/release/xml/tei/odd/Source/Guidelines/fr/guidelines-en.xml">
<moduleRef key="core"/>
<moduleRef key="linking"/>
</schemaSpec></egXML>
would have a similar effect, except that the French language source for the
most recent version of the Guidelines would be used instead.-->
      </p>
      <p>
        The value for the
        <att>source</att>
        attribute may be any form of URI. A set of TEI-conformant
        specifications in a form directly usable by an ODD processor must be available at the
        location
        indicated. When no
        <att>source</att>
        value is supplied, an ODD processor may either raise an error or
        assume that the location of the current release of the TEI Guidelines is intended.
      </p>
      <p>
        If the source is specified in the form of a private URI, the form recommended is
        <code>aaa:x.y.z</code>
        , where
        <code>aaa</code>
        is a prefix indicating the markup language in use,
        and
        <code>x.y.z</code>
        indicates the version number. For example,
        <code>tei:1.2.1</code>
        should be
        used to reference release 1.2.1 of the current TEI Guidelines. When such a URI is used, it
        will
        usually be necessary to translate it before such a file can be used in blind interchange.
      </p>
      <p>
        The effect of a
        <gi>moduleRef</gi>
        element is to include in the schema all declarations provided by
        that module. This may be modified by means of the attributes
        <att>include</att>
        and
        <att>except</att>
        which allow the encoder to supply an explicit lists of elements from the stated module which
        are to be
        included or excluded respectively. For example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-zo"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef
              except="add del orig reg"
              key="core"/>
            <moduleRef
              include="linkGrp link"
              key="linking"/>
          </schemaSpec>
        </egXML>
        The schema specified here will include all the elements supplied by the core module except
        for
        <gi>add</gi>
        ,
        <gi>del</gi>
        ,
        <gi>orig</gi>
        , and
        <gi>reg</gi>
        . It will also include only the
        <gi>linkGrp</gi>
        and
        <gi>link</gi>
        elements from the linking module.
      </p>
      <p>
        Alternatively, the element
        <gi>elementRef</gi>
        may be used to indicate explicitly which elements are
        to be included in a schema. The same effect as the preceding example might thus be achieved
        by the
        following:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ww"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef
              except="add del orig reg"
              key="core"/>
            <elementRef key="linkGrp"/>
            <elementRef key="link"/>
          </schemaSpec>
        </egXML>
        Note that in this last case, there is no need to specify the name of the module from which
        the two
        element declarations are to be found; in the TEI scheme, element names are unique across all
        modules.
        The module is simply a convenient way of grouping together a number of related declarations.
      </p>
      <p>
        In the same way, a schema may select a subset of the attributes available in a specific
        class, 
      using the
        <gi>classRef</gi>
        element to point to an attribute class:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-oq"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="tei"/>
            <!-- ... -->
            <classRef
              include="corresp"
              key="att.global.linking"/>
            <!-- ... -->
          </schemaSpec>
        </egXML>
        Here, only the
        <att>corresp</att>
        attribute is included; the other attributes in the class
        are not available. The same effect can be achieved using
        <att>except</att>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-om"
          xml:lang="en"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="tei"/>
            <!-- ... -->
            <classRef
              except="copyOf exclude next prev sameAs select synch"
              key="att.global.linking"/>
            <!-- ... -->
          </schemaSpec>
        </egXML>
      </p>
      <p>
        A schema may also include declarations for new elements, as in the following example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-ys"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="header"/>
            <moduleRef key="verse"/>
            <elementSpec ident="soundClip">
              <classes>
                <memberOf key="model.pPart.data"/>
              </classes>
            </elementSpec>
          </schemaSpec>
        </egXML>
        A declaration for the element
        <gi scheme="imaginary">soundClip</gi>
        , which is not defined in the TEI
        scheme, will be added to the output schema. This element will also be added to the existing
        TEI class
        <ident type="class">model.pPart.data</ident>
        , and will thus be available in TEI conformant
        documents. Attributes from existing TEI classes could be added to the new element using
        <gi>attRef</gi>
        :
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-de"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="header"/>
            <moduleRef key="verse"/>
            <elementSpec ident="soundClip">
              <classes>
                <memberOf key="model.pPart.data"/>
              </classes>
              <attList>
                <attRef
                  class="att.global.source"
                  key="source"/>
              </attList>
            </elementSpec>
          </schemaSpec>
        </egXML>
        This will provide the
        <att>source</att>
        attribute from the
        <ident type="class">att.global.source</ident>
        class on the new
        <gi scheme="imaginary">soundClip</gi>
        element.
      </p>
      <p>
        A schema might also include re-declarations of existing elements, as in the following
        example:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="TDbuild-egXML-wi"
          xml:lang="und"
          source="#UND">
          <schemaSpec ident="example">
            <moduleRef key="header"/>
            <moduleRef key="teistructure"/>
            <elementSpec
              ident="head"
              mode="change">
              <content>
                <macroRef key="macro.xtext"/>
              </content>
            </elementSpec>
          </schemaSpec>
        </egXML>
        The effect of this is to redefine the content model for the element
        <gi>head</gi>
        as plain text, by
        over-riding the
        <gi>content</gi>
        child of the selected
        <gi>elementSpec</gi>
        . The attribute
        specification
        <code>mode="change"</code>
        has the effect of over-riding only those children elements of
        the
        <gi>elementSpec</gi>
        which appear both in the original specification and in the new specification
        supplied above:
        <gi>content</gi>
        in this example. Note that if the value for
        <att>mode</att>
        were
        <val>replace</val>
        , the effect would be to replace all children elements of the original
        specification with the children elements of the new specification, and thus (in this
        example) to
        delete all of them except
        <gi>content</gi>
        .
      </p>
      <p>
        A schema may not contain more than two declarations for any given component. The value of
        the
        <att>mode</att>
        attribute is used to determine exactly how the second declaration (and its
        constituents) should be combined with the first. The following table summarizes how a
        processor should
        resolve duplicate declarations; the term
        <term>identifiable</term>
        refers to those elements which can
        have a
        <att>mode</att>
        attribute:
        <table xml:id="TDbuild-table-ue">
          <row role="label">
            <cell>mode value</cell>
            <cell>existing declaration</cell>
            <cell>effect</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>no</cell>
            <cell>add new declaration to schema; process its children in add mode</cell>
          </row>
          <row>
            <cell>add</cell>
            <cell>yes</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>replace</cell>
            <cell>yes</cell>
            <cell>
              retain existing declaration; process new children in replace mode; ignore existing
              children
            </cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>change</cell>
            <cell>yes</cell>
            <cell>
              process identifiable children according to their modes; process unidentifiable
              children in
              replace mode; retain existing children where no replacement or change is provided
            </cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>no</cell>
            <cell>raise error</cell>
          </row>
          <row>
            <cell>delete</cell>
            <cell>yes</cell>
            <cell>ignore existing declaration and its children</cell>
          </row>
        </table>
      </p>
    </div>
    <div
      xml:id="ST-aliens"
      type="div3">
      <head>Combining TEI and Non-TEI Modules</head>
      <p>
        In the simplest case, all that is needed to include a non-TEI module in a schema is to
        reference its
        RELAX NG source using the
        <att>url</att>
        attribute on
        <gi>moduleRef</gi>
        . The following specification,
        for example, creates a schema in which declarations from the non-TEI module
        <ident type="file">svg11.rng</ident>
        (defining Standard Vector Graphics) are included. To avoid any risk of name
        clashes, the schema specifies that all TEI patterns generated should be prefixed by the
        string "TEI_".
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-oe"
          xml:lang="und"
          source="#UND">
          <schemaSpec
            ident="testsvg"
            prefix="TEI_"
            start="TEI svg">
            <moduleRef key="header"/>
            <moduleRef key="core"/>
            <moduleRef key="tei"/>
            <moduleRef key="textstructure"/>
            <moduleRef url="svg11.rng"/>
          </schemaSpec>
        </egXML>
      </p>
      <p>
        This specification generates a single schema which might be used to validate either a TEI
        document
        (with the root element
        <gi>TEI</gi>
        ), or an SVG document (with a root element
        <gi>svg:svg</gi>
        ), but
        would
        <emph>not</emph>
        validate a TEI document containing
        <gi>svg:svg</gi>
        or other elements from the
        SVG language. For that to be possible, the
        <gi>svg:svg</gi>
        element must become a member of a TEI
        model class (
        <ptr target="#STEC"/>
        ), so that it may be referenced by other TEI elements. To achieve
        this, we modify the last
        <gi>moduleRef</gi>
        in the above example as follows:
        <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="ST-aliens-egXML-bm"
          xml:lang="und"
          source="#UND">
          <moduleRef url="svg11.rng">
            <content>
              <rng:define
                combine="choice"
                name="TEI_model.graphicLike">
                <rng:ref name="svg"/>
              </rng:define>
            </content>
          </moduleRef>
        </egXML>
      </p>
      <p>
        This states that when the declarations from the
        <ident type="file">svg11.rng</ident>
        module are
        combined with those from the other modules, the declaration for the model class
        <ident type="class">model.graphicLike</ident>
        in the TEI module should be extended to include the element
        <gi>svg:svg</gi>
        as an alternative. This has the effect that elements in the TEI scheme which define
        their content model in terms of that element class (notably
        <gi>figure</gi>
        ) can now include it. A
        RELAX NG schema generated from such a specification can be used to validate documents in
        which the TEI
        <gi>figure</gi>
        element contains any valid SVG representation of a graphic, embedded within an
        <gi>svg:svg</gi>
        element.
      </p>
      <!-- add something on @base attribute ? -->
    </div>
    <div
      xml:id="TD-LinkingSchemas"
      type="div2">
      <head>Linking Schemas to XML Documents</head>
      <p>
        Schemas can be linked to XML documents by means of the
        <tag type="pi">?xml-model?</tag>
        processing
        instruction described in the W3C Working Group Note
        <title level="m">
          Associating Schemas with XML
          documents
        </title>
        (
        <ptr target="https://www.w3.org/TR/xml-model/"/>
        ).
        <tag type="pi">?xml-model?</tag>
        can be used for any type of schema, and may be used for multiple schemas:
        <eg
          xml:space="preserve"><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
<?xml-model href="checkLinks.sch" type="application/xml" schematypens="http://purl.oclc.org/dsdl/schematron" ?>
<?xml-model href="tei_tite.odd" type="application/tei+xml" schematypens="http://www.tei-c.org/ns/1.0" ?>]]></eg>
        This example includes a standard RELAX NG schema, a Schematron schema which might be used
        for checking
        that all pointing attributes point at existing targets, and also a link to the TEI ODD file
        from which
        the RELAX NG schema was generated. See also
        <ptr target="#HDSCHSPEC"/>
        for details of another method
        of linking an ODD specification into your file by including a
        <gi>schemaSpec</gi>
        element in
        <gi>encodingDesc</gi>
        .
      </p>
    </div>
  </div>
  <div
    xml:id="TDformal"
    type="div2">
    <head>Module for Documentation Elements</head>
    <p>
      The module described in this chapter makes available the following components:
      <moduleSpec
        xml:id="DTDDTD"
        ident="tagdocs">
        <idno type="FPI">Documentation Elements</idno>
        <desc
          xml:lang="en"
          versionDate="2019-07-07">
          Documentation of TEI and other XML markup languages
        </desc>
        <desc
          xml:lang="fr"
          versionDate="2018-07-12">
          Éléments de déclaration d’un modèle
        </desc>
        <desc
          xml:lang="zh-TW"
          versionDate="2018-07-12">
          TEI模組說明
        </desc>
        <desc
          xml:lang="it"
          versionDate="2018-07-12">
          Documentazione dei moduli TEI
        </desc>
        <desc
          xml:lang="pt"
          versionDate="2018-07-12">
          Documentação dos módulos TEI
        </desc>
        <desc
          xml:lang="ja"
          versionDate="2018-07-12">
          タグ定義モジュール
        </desc>
      </moduleSpec>
      The selection and combination of modules to form a TEI schema is
    described in
      <ptr target="#STIN"/>
      .
    </p>
    <p>
      The elements described
    in this chapter are all members of one of three classes:
      <ident type="class">model.oddDecl</ident>
      ,
      <ident type="class">model.oddRef</ident>
      , or
      <ident type="class">model.phrase.xml</ident>
      , with the exceptions of
      <gi>schemaSpec</gi>
      (a member of
      <ident type="class">model.divPart</ident>
      ) and both
      <gi>eg</gi>
      and
      <gi>egXML</gi>
      (members of
      <ident type="class">model.common</ident>
      and
      <ident type="class">model.egLike</ident>
      ). All of these classes are
    declared along with the other general TEI classes, in the basic
    structure module documented in
      <ptr target="#ST"/>
      .
    </p>
    <p>
      In addition, some elements are members of the
      <ident type="class">att.identified</ident>
      class, which is documented in
      <ptr target="#TDbuild"/>
      above.
    </p>
    <specGrp>
      <specGrpRef target="#TDSG1"/>
      <specGrpRef target="#TDSG2"/>
      <specGrpRef target="#TDSG3"/>
      <specGrpRef target="#TDSG4"/>
      <specGrpRef target="#TDSG5"/>
    </specGrp>
  </div>
</div>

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
@@ -534,27 +534,21 @@
       <p>When, as here, an example contains valid XML markup, the <gi>egXML</gi> element should be used. In
         such a case, it will clearly be necessary to distinguish the markup within the example from the markup
         of the document itself. In an XML environment, this is easily done by using a different name space for
         the content of the <gi>egXML</gi> element. For example:
-        <eg
-        xml:space='preserve'
-      ><![CDATA[<p>The <gi>term</gi> element may be used 
+        <eg xml:space='preserve'><![CDATA[<p>The <gi>term</gi> element may be used 
 to mark any technical term, thus:
 <egXML xmlns="http://www.tei-c.org/ns/Examples">
   This <term>recursion</term> is 
   giving me a headache.</egXML></p>]]></eg></p>
       <p>Alternatively, the XML tagging within an example may be <soCalled>escaped</soCalled>, either by using
         entity references to represent the opening angle bracket, or by wrapping the whole example in a CDATA
-        marked section: <eg
-        xml:space='preserve'
-      ><![CDATA[<p>The <gi>term</gi> element may be used 
+        marked section: <eg xml:space='preserve'><![CDATA[<p>The <gi>term</gi> element may be used 
 to mark any technical term, thus:
 <egXML xmlns="http://www.tei-c.org/ns/Examples">
   This &lt;term&gt;recursion&lt;/term&gt; is 
   giving me a headache.</egXML></p>]]></eg> or, equivalently:
-        <eg
-        xml:space='preserve'
-      ><![CDATA[<p>The <gi>term</gi> element may be used 
+        <eg xml:space='preserve'><![CDATA[<p>The <gi>term</gi> element may be used 
 to mark any technical term, thus:
 <egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
   This <term>recursion</term> is 
   giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
@@ -1226,10 +1220,9 @@
         </egXML>
            indicating that the <att>target</att> attribute may take any number of values, each being of the
           same datatype, namely the TEI data specification <ident>teidata.pointer</ident>. As is usual in XML,
           multiple values for a single attribute are separated by one or more white space characters. Hence,
-          values such as <code>#a #b #c</code> or <code
-        ><![CDATA[http://example.org
+          values such as <code>#a #b #c</code> or <code><![CDATA[http://example.org
             http://www.tei-c.org/index.xml]]></code> may be supplied.
           <!-- add discussion of string vs multiple tokens? -->
         </p>
       </div>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns='http://www.tei-c.org/ns/1.0'
  xmlns:rng='http://relaxng.org/ns/structure/1.0'
  xmlns:sch='http://purl.oclc.org/dsdl/schematron'
  xmlns:xi='http://www.w3.org/2001/XInclude'
  type='div1'
  xml:id='TD'
  n='27'
>
  <head>Documentation Elements</head>
  <p>This chapter describes a module which may be used for the documentation of the XML elements and element
    classes which make up any markup scheme, in particular that described by the TEI Guidelines, and also for
    the automatic generation of schemas or DTDs conforming to that documentation. It should be used also by
    those wishing to customize or modify these Guidelines in a conformant manner, as further described in
    chapters <ptr target='#MD' /> and <ptr target='#CF' /> and may also be useful in the documentation of any
    other comparable encoding scheme, even though it contains some aspects which are specific to the TEI and
    may not be generally applicable.</p>
  <p>An overview of the kind of processing environment envisaged for the module described by this chapter may
    be helpful. In the remainder of this chapter we refer to software which provides such a processing
    environment as an <term>ODD processor</term>.<note place='bottom'>ODD is short for <q>One Document Does it
        all</q>, and was the name invented by the original TEI Editors for the predecessor of the system
      currently used for this purpose. See further <ptr target='#Burnard1995b' /> and <ptr
    target='#TD-BIBL-01'
  />.</note> Like any other piece of XML software, an ODD processor may be instantiated in many ways: the
    current system uses a number of XSLT stylesheets which are freely available from the TEI, but this
    specification makes no particular assumptions about the tools which will be used to provide an ODD
    processing environment.</p>
  <p>As the name suggests, an ODD processor uses a single XML document to generate multiple outputs. These
    outputs will include: <list rend='bulleted'>
    <item>formal reference documentation for elements, attributes, element classes, patterns, etc. such as
        those provided in <ptr target='#REF-ELEMENTS' /> below;</item>
    <item>detailed descriptive documentation, embedding some parts of the formal reference documentation,
        such as the tag description lists provided in this and other chapters of these Guidelines;</item>
    <item>declarative code for one or more XML schema languages, such as RELAX NG, W3C Schema, ISO
        Schematron, or DTD.</item>
    <!-- item>declarative code for fragments which can be assembled to make up
an XML Document Type Declaration.</item-->
  </list>
  </p>
  <p>The input required to generate these outputs consists of running prose, and special purpose elements
    documenting the components (elements, classes, etc.) which are to be declared in the chosen schema
    language. All of this input is encoded in XML using elements defined in this chapter. In order to support
    more than one schema language, these elements constitute a comparatively high-level model which can then
    be mapped by an ODD processor to the specific constructs appropriate for the schema language in use.
    Although some modern schema languages such as RELAX NG or W3C Schema natively support self-documentary
    features of this kind, we have chosen to retain the ODD model, if only for reasons of compatibility with
    earlier versions of these Guidelines. For reasons of backwards compatibility, the ISO standard XML schema
    language RELAX NG (<ptr target='http://www.relaxng.org' />) may be used as a means of declaring content
    models and datatypes, but it is also possible to express content models using native TEI XML constructs.
    We also use the ISO Schematron language to define additional constraints beyond those expressed in the
    content model, as further discussed in <ptr target='#TDTAGCONS' /> below.</p>
  <p>In the TEI system, a <term>schema</term> is built by combining element and attribute declarations, more
    or less as required. Each element is documented by an appropriate <term>specification element</term> and
    has an identifier unique across the whole TEI scheme. For convenience, these specifications are grouped
    into a number of discrete <term>modules</term>, which can also be combined more or less as required. Each
    major chapter of these Guidelines defines a distinct module. Each module declares a number of
      <term>elements</term> specific to that module, and may also populate particular <term>classes</term>.
    All classes are available globally, irrespective of the module in which they are declared; particular
    modules extend the meaning of a class by adding elements or attributes to it. Wherever possible, element
    content models are defined in terms of classes rather than in terms of specific elements. Modules can also
    declare particular <term>patterns</term>, which act as short-cuts for commonly used content models or
    class references.</p>
  <p>In the present chapter, we discuss the components needed to support this system. In addition, section
      <ptr target='#TDphrase' /> discusses some general purpose elements which may be useful in any kind of
    technical documentation, wherever there is need to talk about technical features of an XML encoding such
    as element names and attributes. Section <ptr target='#TDmodules' /> discusses the elements which are used
    to document XML <term>modules</term> and their high-level components. Section <ptr target='#TDcrystals' />
    discusses the elements which document XML elements and their attributes, element classes, and generic
    patterns or macros. Finally, section <ptr target='#TDformal' /> provides a summary overview of the elements
    provided by this module.</p>
  <div type='div2' xml:id='TDphrase'>
    <head>Phrase Level Documentary Elements</head>
    <div type='div3' xml:id='TDphraseTE'>
      <head>Phrase Level Terms</head>
      <p>In any kind of technical documentation, the following phrase-level elements may be found useful for
        marking up strings of text which need to be distinguished from the running text because they come from
        some formal language: <specList>
        <specDesc key='code' atts='lang' />
        <specDesc key='ident' />
      </specList> Like other phrase-level elements used to indicate the semantics of a typographically
        distinct string, these are members of the <ident type='class'>model.emphLike</ident> class. They are
        available anywhere that running prose is permitted when the module defined by this chapter is included
        in a schema.</p>
      <p>The <gi>code</gi> and <gi>ident</gi> elements are intended for use when citing brief passages in some
        formal language such as a programming language, as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDphraseTE-egXML-mq' source='#UND'>
        <p>If the variable <ident>z</ident> has a value of zero, a statement such as <code>x=y/z</code> will
            usually cause a fatal error.</p>
      </egXML>
      </p>
      <p>If the cited phrase is a mathematical or chemical formula, the more specific <gi>formula</gi> element
        defined by the <ident type='module'>figures</ident> module (<ptr target='#FTFOR' />) may be more
        appropriate.</p>
      <p>A further group of similar phrase-level elements is also defined for the special case of representing
        parts of an XML document: <specList>
        <specDesc key='att' />
        <specDesc key='gi' />
        <specDesc key='tag' />
        <specDesc key='val' />
      </specList> These elements constitute the <ident type='class'>model.phrase.xml</ident> class, which is
        also a subclass of <ident type='class'>model.phrase</ident>. They are also available anywhere that
        running prose is permitted when the module defined by this chapter is included in a schema.</p>
      <p>As an example of the recommended use of these elements, we quote from an imaginary TEI working paper:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDphraseTE-egXML-ak' source='#NONE'>
        <p>The <gi>gi</gi> element is used to tag element
            names when they appear in the text; the <gi>tag</gi> element however is used to show how a tag as
            such might appear. So one might talk of an occurrence of the <gi>blort</gi> element which had been
            tagged <tag>blort type='runcible'</tag>. The <att>type</att> attribute may take any name token as
            value; the default value is <val>spqr</val>, in memory of its creator.</p>
      </egXML>
      </p>
      <p>Within technical documentation, it is also often necessary to provide more extended examples of usage
        or to present passages of markup for discussion. The following special elements are provided for these
        purposes: <specList>
        <specDesc key='eg' />
        <specDesc key='egXML' />
      </specList>
      </p>
      <p>Like the <gi>code</gi> element, the <gi>egXML</gi> element is used to mark strings of formal code, or
        passages of XML markup. The <gi>eg</gi> element may be used to enclose any kind of example, which will
        typically be rendered as a distinct block, possibly using particular formatting conventions, when the
        document is processed. It is a specialized form of the more general <gi>q</gi> element provided by the
        TEI core module. In documents containing examples of XML markup, the <gi>egXML</gi> element should be
        used for preference, as further discussed below in <ptr target='#TDeg' />, since the content of this
        element can be checked for well-formedness.</p>
      <p>These elements are added to the class <ident type='class'>model.egLike</ident> when this module is
        included in a schema. That class is a part of the general <ident type='class'>model.inter</ident>
        class, thus permitting <gi>eg</gi> or <gi>egXML</gi> elements to appear either within or between
        paragraph-like elements.</p>
    </div>
    <div type='div3' xml:id='TDphraseEA'>
      <head>Element and Attribute Descriptions</head>
      <p>Within the body of a document using this module, the following elements may be used to reference
        parts of the specification elements discussed in section <ptr target='#TDcrystals' />, in particular
        the brief prose descriptions these provide for elements and attributes. <specList>
        <specDesc key='specList' />
        <specDesc key='specDesc' atts='atts' />
      </specList>
      </p>
      <p>TEI practice recommends that a <gi>specList</gi> listing the elements under discussion introduce each
        subsection of a module's documentation. The source for the present section, for example, begins as
        follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDphraseEA-egXML-jl' source='#SELF'>
        <div>
          <head>Element and Attribute Descriptions</head>
          <p
          >Within the body of a document using this module, the following elements may be used to reference parts of the specification elements
discussed in section <ptr
            target='#TDcrystals'
          />, in particular the brief prose descriptions these provide for elements and attributes.
              <specList>
            <specDesc key='specList' />
            <specDesc key='specDesc' atts='atts' />
          </specList></p>
          <p>TEI practice recommends that a <gi>specList</gi> listing the elements under … </p>
          <!-- ... -->
        </div>
      </egXML>
      </p>
      <p>When formatting the <gi>ptr</gi> element in this example, an ODD processor might simply generate the
        section number and title of the section referred to, perhaps additionally inserting a link to the
        section. In a similar way, when processing the <gi>specDesc</gi> elements, an ODD processor may
        recover relevant details of the elements being specified (<gi>specList</gi> and <gi>specDesc</gi> in
        this case) from their associated declaration elements: typically, the details recovered will include a
        brief description of the element and its attributes. These, and other data, will be stored in a
        specification element elsewhere within the current document, or they may be supplied by the ODD
        processor in some other way, for example from a database. For this reason, the link to the required
        specification element is always made using a TEI-defined key rather than an XML IDREF value. The ODD
        processor uses this key as a means of accessing the specification element required. There is no
        requirement that this be performed using the XML ID/IDREF mechanism, but there is an assumption that
        the identifier be unique.</p>
      <p>A <gi>specDesc</gi> generates in the documentation the identifier, and also the contents of the
          <gi>desc</gi> child of whatever specification element is indicated by its <att>key</att> attribute,
        as in the example above. Documentation for any attributes specified by the <att>atts</att> attribute
        will also be generated as an associated attribute list.</p>
      <specGrp xml:id='TDSG1' n='Phrase-level elements for tag documentation'>
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/att.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/code.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/eg.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/egXML.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/gi.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/ident.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/tag.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/val.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specList.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specDesc.xml' />
      </specGrp>
    </div>
  </div>
  <div type='div2' xml:id='TDmodules'>
    <head>Modules and Schemas</head>
    <p>As mentioned above, the primary purpose of this module is to facilitate the documentation and creation
      of an XML schema derived from the TEI Guidelines. The following elements are provided for this purpose: <specList>
      <specDesc key='schemaSpec' />
      <specDesc key='moduleSpec' />
      <specDesc key='moduleRef' atts='include except' />
      <specDesc key='specGrp' />
      <specDesc key='specGrpRef' />
      <specDesc key='attRef' />
      <specDesc key='elementRef' />
    </specList>
      <!-- HIC DESUNT MULTA --> A <term>module</term> is a convenient way of grouping together element and
      other declarations, and of associating an externally-visible name with the resulting group. A
        <term>specification group</term> performs essentially the same function, but the resulting group is
      not accessible outside the scope of the ODD document in which it is defined, whereas a module can be
      accessed by name from any TEI schema specification. Elements, and their attributes, element classes, and
      patterns are all individually documented using further elements described in section <ptr
      target='#TDcrystals'
    /> below; part of that specification includes the name of the module to which the
      component belongs.</p>
    <p>An ODD processor generating XML DTD or schema fragments from a document marked up according to the
      recommendations of this chapter will generate such fragments for each <gi>moduleSpec</gi> element found.
      For example, the chapter documenting the TEI module for names and dates contains a module specification
      like the following:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDmodules-egXML-au' source='#SELF'>
      <moduleSpec ident='namesdates'>
        <idno type='FPI'>Names and Dates</idno>
        <desc>Additional elements for names and dates</desc>
      </moduleSpec>
    </egXML>
       together with specifications for all the elements, classes, and patterns which make up that module,
      expressed using <gi>elementSpec</gi>, <gi>classSpec</gi>, or <gi>macroSpec</gi> elements as appropriate.
      (These elements are discussed in section <ptr target='#TDcrystals' /> below.) Each of those
      specifications carries a <att>module</att> attribute, the value of which is <code>namesdates</code>. An
      ODD processor encountering the <gi>moduleSpec</gi> element above can thus generate a schema fragment for
      the TEI <ident type='module'>namesdates</ident> module that includes declarations for all the elements
      (etc.) which reference it.</p>
    <p>In most realistic applications, it will be desirable to combine more than one module together to form a
      complete <term>schema</term>. A schema consists of references to one or more modules or specification
      groups, and may also contain explicit declarations or redeclarations of elements (see further <ptr
      target='#TDbuild'
    />). Any combination of modules can be used to create a schema <note
      place='bottom'
    >The distinction between base and additional tagsets in earlier versions of the TEI scheme has not
        been carried forward into P5.</note>
    </p>
    <p>A schema can combine references to TEI modules with references to other (non-TEI) modules using
      different namespaces, for example to include mathematical markup expressed using MathML in a TEI
      document. By default, the effect of combining modules is to allow all of the components declared by the
      constituent modules to coexist (where this is syntactically possible: where it is not—for example,
      because of name clashes—a schema cannot be generated). It is also possible to over-ride declarations
      contained by a module, as further discussed in section <ptr target='#TDbuild' /></p>
    <p>It is often convenient to describe and operate on sets of declarations smaller than the whole, and to
      document them in a specific order: such collections are called <term>specGrps</term> (specification
      groups). Individual <gi>specGrp</gi> elements are identified using the global <att>xml:id</att>
      attribute, and may then be referenced from any point in an ODD document using the <gi>specGrpRef</gi>
      element. This is useful if, for example, it is desired to describe particular groups of elements in a
      specific sequence. Note however that the order in which element declarations appear within the schema
      code generated from an ODD file element is not in general affected by the order of declarations within a
        <gi>specGrp</gi>.</p>
    <p>An ODD processor will generate a piece of schema code corresponding with the declarations contained by
      a <gi>specGrp</gi> element in the documentation being output, and a cross-reference to such a piece of
      schema code when processing a <gi>specGrpRef</gi>. For example, if the input text reads
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDmodules-egXML-yd' source='#NONE'>
      <p>This module contains three red elements: <specGrp xml:id='RED'>
        <elementSpec ident='beetroot'>
          <!-- ... -->
        </elementSpec>
        <elementSpec ident='east'>
          <!-- ... -->
        </elementSpec>
        <elementSpec ident='rose'>
          <!-- ... -->
        </elementSpec>
      </specGrp> and two blue ones: <specGrp xml:id='BLUE'>
        <elementSpec ident='sky'>
          <!-- ... -->
        </elementSpec>
        <elementSpec ident='bayou'>
          <!-- ... -->
        </elementSpec>
      </specGrp></p>
    </egXML>
       then the output documentation will replace the two <gi>specGrp</gi> elements above with a
      representation of the schema code declaring the elements <gi scheme='imaginary'>beetroot</gi>, <gi
      scheme='imaginary'
    >east</gi>, and <gi scheme='imaginary'>rose</gi> and that declaring the elements <gi
      scheme='imaginary'
    >sky</gi> and <gi scheme='imaginary'>bayou</gi> respectively. Similarly, if the
      input text contains elsewhere a passage such as
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDmodules-egXML-oo' source='#NONE'>
      <div>
        <head>An overview of the imaginary module</head>
        <p>The imaginary module contains declarations for coloured things: <specGrpRef target='#RED' />
            <specGrpRef target='#BLUE' />
          </p>
      </div>
    </egXML>
       then the <gi>specGrpRef</gi> elements may be replaced by an appropriate piece of reference text such as
        <q>The RED elements were declared in section 4.2 above</q>, or even by a copy of the relevant
      declarations. As stated above, the order of declarations within the imaginary module described above
      will not be affected in any way. Indeed, it is possible that the imaginary module will contain
      declarations not present in any specification group, or that the specification groups will refer to
      elements that come from different modules. Specification groups are always local to the document in
      which they are defined, and cannot be referenced externally (unlike modules).</p>
    <specGrp xml:id='TDSG2' n='Modules and Specification Groups'>
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/classRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/elementRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/macroRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/moduleRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/moduleSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/schemaSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specGrp.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specGrpRef.xml' />
      <!--&stringVal;-->
    </specGrp>
  </div>
  <div type='div2' xml:id='TDcrystals'>
    <head>Specification Elements</head>
    <p>The following elements are used to specify elements, classes, patterns, and datatypes: <specList>
      <specDesc key='elementSpec' />
      <specDesc key='classSpec' atts='generate' />
      <specDesc key='macroSpec' />
      <specDesc key='dataSpec' />
    </specList>
    </p>
    <p>Unlike most elements in the TEI scheme, each of these <soCalled>specification elements</soCalled> has a
      fairly rigid internal structure consisting of a large number of child elements which are always
      presented in the same
      order.
      Furthermore, since these elements all describe markup objects in broadly similar ways, they have several
      child elements in common. In the remainder of this chapter, we discuss first the elements which are
      common to all the specification elements, and then those which are specific to a particular type.</p>
    <p>Specification elements may appear at any point in an ODD document, both between and within paragraphs
      as well as inside a <gi>specGrp</gi> element, but the specification element for any particular component
      may only appear once (except in the case where a modification is being defined; see further <ptr
      target='#TDbuild'
    />). The order in which they appear will not affect the order in which they are
      presented within any schema module generated from the document. In documentation mode, however, an ODD
      processor will output the schema declarations corresponding with a specification element at the point in
      the text where they are encountered, provided that they are contained by a <gi>specGrp</gi> element,
      <!--. It will usually be convenient to group such declarations
together in some kind of logical sequence using the <gi>specGrp</gi>
element -->
      as discussed in the previous section. An ODD processor will also associate all declarations found with
      the nominated module, thus including them within the schema code generated for that module, and it will
      also generate a full reference description for the object concerned in a catalogue of markup objects.
      These latter two actions always occur irrespective of whether or not the declaration is included in a
        <gi>specGrp</gi>.</p>
    <specGrp xml:id='TDSG3' n='Specification elements'>
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/elementSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/classSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/dataSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/macroSpec.xml' />
    </specGrp>
  </div>
  <div type='div3' xml:id='TDcrystalsCE'>
    <head>Common Elements</head>
    <p>This section discusses the child elements common to all of the specification elements; some of these
      are defined in the core module (<ptr target='#COHTG' />). These child elements are used to specify the
      naming, description, exemplification, and classification of the specification elements.</p>
    <div type='div4' xml:id='TDcrystalsCEdc'>
      <head>Description of Components</head>
      <p>
        <specList>
          <specDesc key='gloss' />
          <specDesc key='desc' />
          <specDesc key='equiv' atts='uri filter name predicate' />
          <specDesc key='altIdent' />
          <specDesc key='listRef' />
          <specDesc key='remarks' />
        </specList>
      </p>
      <p>The <gi>gloss</gi> element may be used to provide a brief explanation for the name of the object if
        this is not self-explanatory. For example, the specification for the element <gi>ab</gi> used to mark
        arbitrary blocks of text begins as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-gu'>
        <elementSpec module='linking' ident='ab'>
          <gloss>anonymous block</gloss>
          <!--... -->
        </elementSpec>
      </egXML>
         A <gi>gloss</gi> may also be supplied for an attribute name or an attribute value in similar
        circumstances:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-vf'>
        <valList type='open'>
          <valItem ident='susp'>
            <gloss>suspension</gloss>
            <desc>the abbreviation provides the first letter(s) of the word or phrase, omitting the
                remainder.</desc>
          </valItem>
          <valItem ident='contr'>
            <gloss>contraction</gloss>
            <desc>the abbreviation omits some letter(s) in the middle.</desc>
          </valItem>
          <!--...-->
        </valList>
      </egXML>
      </p>
      <p>Note that the <gi>gloss</gi> element is needed to explain the significance of the identifier for an
        item only when this is not apparent, for example because it is abbreviated, as in the above example.
        It should not be used to provide a full description of the intended meaning (this is the function of
        the <gi>desc</gi> element), nor to comment on equivalent values in other schemes (this is the purpose
        of the <gi>equiv</gi> element), nor to provide alternative versions of the <att>ident</att> attribute
        value in other languages (this is the purpose of the <gi>altIdent</gi> element).</p>
      <p>The contents of the <gi>desc</gi> element provide a brief characterization of the intended function
        of the object being documented in a form that permits its quotation out of context, as in the
        following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-ly'>
        <elementSpec module='core' ident='foreign'>
          <!--... -->
          <desc xml:lang='en' versionDate='2007-07-21'>identifies a word or phrase as belonging to some
              language other than that of the surrounding text. </desc>
          <!--... -->
        </elementSpec>
      </egXML>
         By convention, a <gi>desc</gi> element begins with a verb such as <mentioned>contains</mentioned>,
          <mentioned>indicates</mentioned>, <mentioned>specifies</mentioned>, etc. and contains a single
        clause.</p>
      <p>Both the <gi>gloss</gi> and <gi>desc</gi> elements (in
        addition to <gi>exemplum</gi>, <gi>remarks</gi>, and
        <gi>valDesc</gi>) are members of <ident type='class'>att.translatable</ident>, and thus carry the
        <att>versionDate</att> attributre. Where specifications are
        supplied in multiple languages, these elements may be repeated
        as often as needed. Each such element should carry both an
        <att>xml:lang</att> and a <att>versionDate</att> attribute to
        indicate the language used and the date on which the
        translated text was last checked against its source.</p>
      <xi:include href='../../Specs/att.translatable.xml' />
      <p>The <gi>equiv</gi> element is used to document equivalencies between the concept represented by this
        object and the same concept as described in other schemes or ontologies. The <att>uri</att> attribute
        is used to supply a pointer to some location where such external concepts are defined. For example, to
        indicate that the TEI <gi>death</gi> element corresponds to the concept defined by the CIDOC CRM
        category E69, the declaration for the former might begin as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-jz' source='#UND'>
        <elementSpec module='namesdates' ident='death'>
          <equiv name='E69' uri='http://cidoc.ics.forth.gr/' />
          <desc>
            <!--... -->
          </desc>
        </elementSpec>
      </egXML>
      </p>
      <p>The <gi>equiv</gi> element may also be used to map newly-defined elements onto existing constructs in
        the TEI, using the <att>filter</att> and <att>name</att> attributes to point to an implementation of
        the mapping. This is useful when a TEI customization (see <ptr target='#MD' />) defines
          <soCalled>shortcuts</soCalled> for convenience of data entry or markup readability. For example,
        suppose that in some TEI customization an element <gi scheme='imaginary'>bo</gi> has been defined
        which is conceptually equivalent to the standard markup construct <tag>hi rend='bold'</tag>. The
        following declarations would additionally indicate that instances of the <gi
        scheme='imaginary'
      >bo</gi> element can be converted to canonical TEI by obtaining a filter from the URI specified, and
        running the procedure with the name <ident>bold</ident>. The <att>mimeType</att> attribute specifies
        the language (in this case XSL) in which the filter is written:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-mf'>
        <elementSpec ident='bo' ns='http://www.example.com/ns/nonTEI'>
          <equiv filter='http://www.example.com/equiv-filter.xsl' mimeType='text/xsl' name='bold' />
          <gloss>bold</gloss>
          <desc>contains a sequence of characters rendered in a bold face.</desc>
          <!-- ... -->
        </elementSpec>
      </egXML>
      </p>
      <p>The <gi>altIdent</gi> element is used to provide an alternative name for an object, for example using
        a different natural language. Thus, the following might be used to indicate that the <gi>abbr</gi>
        element should be identified using the German word <foreign>Abkürzung</foreign>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-aq' xml:lang='de'>
        <elementSpec ident='abbr' mode='change'>
          <altIdent xml:lang='de'>Abkürzung</altIdent>
          <!--...-->
        </elementSpec>
      </egXML>
         In the same way, the following specification for the <gi>graphic</gi> element indicates that the
        attribute <att>url</att> may also be referred to using the alternate identifier <ident>href</ident>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-ic' xml:lang='und'>
        <elementSpec ident='graphic' mode='change'>
          <attList>
            <attDef mode='change' ident='url'>
              <altIdent>href</altIdent>
            </attDef>
            <!-- ... -->
          </attList>
        </elementSpec>
      </egXML>
      </p>
      <p>By default, the <gi>altIdent</gi> of a component is identical to the value of its <att>ident</att>
        attribute.</p>
      <p>The <gi>remarks</gi> element contains any additional commentary about how the item concerned may be
        used, details of implementation-related issues, suggestions for other ways of treating related
        information etc., as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-su'>
        <elementSpec module='core' ident='foreign'>
          <!--... -->
          <remarks>
            <p>This element is intended for use only where no other element is available to mark the phrase
                or words concerned. The global <att>xml:lang</att> attribute should be used in preference to
                this element where it is intended to mark the language of the whole of some text element.</p>
            <p>The <gi>distinct</gi> element may be used to identify phrases belonging to sublanguages or
                registers not generally regarded as true languages.</p>
          </remarks>
          <!--... -->
        </elementSpec>
      </egXML>
      </p>
      <p> A specification element will usually conclude with a list of references, each tagged using the
        standard <gi>ptr</gi> element, and grouped together into a <gi>listRef</gi> element: in the case of
        the <gi>foreign</gi> element discussed above, the list is as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-wm' xml:lang='und' source='#UND'>
        <listRef>
          <ptr target='#COHQHF' />
        </listRef>
      </egXML>
         where the value <val>COHQF</val> is the identifier of the section in these Guidelines where this
        element is fully documented.</p>
    </div>
    <div type='div4' xml:id='TDeg'>
      <head>Exemplification of Components</head>
      <p>
        <specList>
          <specDesc key='exemplum' />
          <specDesc key='eg' />
          <specDesc key='egXML' atts='valid source' />
        </specList>
      </p>
      <p>The <gi>exemplum</gi> element is used to combine a single illustrative example with an optional
        paragraph of commentary following or preceding it. The illustrative example itself may be marked up
        using either the <gi>eg</gi> or the <gi>egXML</gi> element.</p>
      <p>The <att>source</att> attribute may be used on either element to indicate the source from which an
        example is taken, typically by means of a pointer to an entry in an associated bibliography, as in the
        following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDeg-egXML-bv' xml:lang='fr'>
  &lt;exemplum versionDate="2008-04-06" xml:lang="fr"&gt;
  &lt;p&gt;L'element &lt;gi&gt;foreign&lt;/gi&gt; s'applique également aux termes considerés étrangers.&lt;/p&gt;
    &lt;egXML xmlns="http://www.tei-c.org/ns/Examples" source="#fr-ex-Queneau_Journ"&gt;
      &lt;p&gt;Pendant ce temps-là, dans le bureau du rez- de-chaussée, les secrétaires faisaient du
        &lt;foreign xml:lang="en"&gt;hulla-hoop&lt;/foreign&gt;.&lt;/p&gt;
    &lt;/egXML&gt;
  &lt;/exemplum&gt;
</egXML>
      </p>
      <p>When, as here, an example contains valid XML markup, the <gi>egXML</gi> element should be used. In
        such a case, it will clearly be necessary to distinguish the markup within the example from the markup
        of the document itself. In an XML environment, this is easily done by using a different name space for
        the content of the <gi>egXML</gi> element. For example:
        <eg xml:space='preserve'><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This <term>recursion</term> is 
  giving me a headache.</egXML></p>]]></eg></p>
      <p>Alternatively, the XML tagging within an example may be <soCalled>escaped</soCalled>, either by using
        entity references to represent the opening angle bracket, or by wrapping the whole example in a CDATA
        marked section: <eg xml:space='preserve'><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This &lt;term&gt;recursion&lt;/term&gt; is 
  giving me a headache.</egXML></p>]]></eg> or, equivalently:
        <eg xml:space='preserve'><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
  This <term>recursion</term> is 
  giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
        However, escaping the markup in this way will make it impossible to validate, and should therefore
        generally be avoided.</p>
      <p>If the XML contained in an example is not well-formed then it must either be enclosed in a CDATA
        marked section, or <soCalled>escaped</soCalled> as above: this applies whether the <gi>eg</gi> or
          <gi>egXML</gi> is used. The <att>valid</att> attribute on <gi>egXML</gi> may be used to indicate the
        XML validity of the example with respect to some schema, as being valid, invalid, or feasibly valid.</p>
      <p>The <gi>egXML</gi> element should not be used to tag non-XML examples: the general purpose
          <gi>eg</gi> or <gi>q</gi> elements should be used for such purposes.</p>
    </div>
    <div type='div4' xml:id='TDcrystalsCEcl'>
      <head>Classification of Components</head>
      <p>In the TEI scheme elements are assigned to one or more <term>classes</term>, which may themselves
        have subclasses. The following elements are used to indicate class membership: <specList>
        <specDesc key='classes' />
        <specDesc key='memberOf' atts='key' />
      </specList>
      </p>
      <p>The <gi>classes</gi> element appears within either the <gi>elementSpec</gi> or <gi>classSpec</gi>
        element. It specifies the classes of which the element or class concerned is a member by means of one
        or more <gi>memberOf</gi> child elements. Each such element references a class by means of its
          <att>key</att> attribute. Classes themselves are defined by the <gi>classSpec</gi> element described
        in section <ptr target='#TDCLA' /> below.</p>
      <p>For example, to show that the element <gi>gi</gi> is a member of the class <ident
        type='class'
      >model.phrase.xml</ident>, the <gi>elementSpec</gi> which documents this element contains the
        following <gi>classes</gi> element:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEcl-egXML-tu' xml:lang='und' source='#UND'>
        <classes>
          <memberOf key='model.phrase.xml' />
        </classes>
      </egXML>
      </p>
      <specGrp xml:id='TDSG4' n='Common specification elements'>
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/remarks.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/listRef.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/exemplum.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/classes.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/memberOf.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/equiv.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/altIdent.xml' />
      </specGrp>
    </div>
  </div>
  <div type='div3' xml:id='TDTAG'>
    <head>Element Specifications</head>
    <p>The <gi>elementSpec</gi> element is used to document an element
    type, together with its associated attributes. In addition to the
    elements listed above, it may contain the following subcomponents:
    <specList>
      <specDesc key='content' atts='autoPrefix' />
      <specDesc key='constraintSpec' atts='scheme' />
      <specDesc key='attList' atts='org' />
      <specDesc key='model' atts='behaviour' />
    </specList>
    </p>
    <p>These subcomponents are discussed in the following sections.</p>
    <div xml:id='DEFCON'>
      <head>Defining Content Models</head>
      <p>As described in <ptr target='#SG132' /> and <ptr target='#SG143' />, the <term
      >content</term> of the element being
      defined — that is, what elements are allowed inside it, and in
      what order they are permitted — is described by its
      <term>content model</term>. The content model is defined by the
      <gi>content</gi> child of <gi>elementSpec</gi>. There are three
      distinctly different ways of specifying a content model:
      <list rend='bulleted'>
        <item>The content model can be described using TEI elements
        defined by this chapter, as discussed in <ptr target='#DEFCONTEI' /> immediately below. Two such TEI elements
        that may be used to define a content model are
        <gi>dataRef</gi> and <gi>valList</gi>. But because these are
        most often used to define attribute values, they are discussed
        separately near the beginning and towards the end of <ptr target='#TDATTvs' />, respectively.</item>
        <item>Alternatively, and primarily for backwards
        compatibility, the content model may be expressed using a
        RELAX NG pattern. This is discussed in <ptr target='#TDTAGCONT' />, below.</item>
        <item>Lastly, content models may be expressed using a schema
        language other than TEI or RELAX NG, but no further
        recommendations on doing so are provided by these
        Guidelines.</item>
      </list></p>
      <div xml:id='DEFCONTEI'>
        <head>Defining Content Models: TEI</head>
        <p>In the simplest case, the content model of an element may
        be expressed using a single <gi>empty</gi> element as the only
        child of <gi>content</gi>. This describes the element being
        defined as <term>empty</term>, meaning a valid instance of
        said element can not have any content.<note place='bottom'>It
        would still be allowed to contain comments or processing
        instructions, as these are not considered part of the content
        model.</note>
        <specList>
          <specDesc key='empty' />
        </specList>
      </p>
        <p>More commonly, one or more of the following elements are used
      to define a content model:
      <specList>
          <specDesc key='elementRef' />
          <specDesc key='anyElement' />
          <specDesc key='classRef' />
          <specDesc key='macroRef' />
        </specList>
      </p>
        <p>An <gi>elementRef</gi> provides the name of an element which
      may appear at a certain point in a content model. An
      <gi>anyElement</gi> also asserts that an element may appear at a
      certain point in a content model, but rather than providing the
      name of a particular element type that may appear, any element
      regardless of its name may appear (and may have any attributes).
      A <gi>classRef</gi> provides the name of a model class, members
      of which may appear at a certain point in content model.<note place='bottom'>The <gi
        >classRef</gi> element may be used to
      refer to attribute classes, but this should not be done within a
      <gi>content</gi>.</note> A <gi>macroRef</gi> provides the name
      of a predefined macro, the expansion of which is to be inserted
      at a certain point in a content model.</p>
        <p>These three elements are all members of an attribute class
      which provides attributes that further modify their significance
      as follows:
      <specList>
          <specDesc key='att.repeatable' atts='minOccurs maxOccurs' />
        </specList>
      </p>
        <p>Additionally, three wrapper elements are provided to indicate
      whether the components listed as their children form a sequence,
      an alternation, or are interleaved:
      <specList>
          <specDesc key='sequence' />
          <specDesc key='alternate' />
          <specDesc key='interleave' />
        </specList>
      Note, however, that current ODD processing software will
      not be able to convert a content model that uses <gi>interleave</gi>
      to a DTD. These <title>Guidelines</title> recommend against
      using <gi>interleave</gi> when generating XSD schemas, as not
      all cases of interleave can be expressed in XSD (especially
      those that are likely to be the most useful).</p>
        <p>These three wrapper elements are also members of <ident
          type='class'
        >att.repeatable</ident>. References listed as
      children of <gi>sequence</gi> must appear in the order and
      cardinality specified whereas references listed as children
      of <gi>interleave</gi> may appear in any order. Only one of the 
      references listed as children of <gi>alternate</gi> may appear, although the
      cardinality of the <gi>alternate</gi> itself applies. Thus the
      following fanciful content model permits either any number of
      <gi>ptr</gi> elements (except zero) or any number of
      <gi>ref</gi> elements (except zero); at least one element must
      be present, but having both a <gi>ptr</gi> and a <gi>ref</gi> would be
      invalid.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='DEFCONTEI-egXML-hd' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <elementRef key='ptr' minOccurs='1' maxOccurs='unbounded' />
              <elementRef key='ref' minOccurs='1' maxOccurs='unbounded' />
            </alternate>
          </content>
        </egXML>
      However, the following content model permits any number of
      either <gi>ptr</gi> or <gi>ref</gi> elements (except zero); one
      element must be present, and having both <gi>ptr</gi> elements
      and <gi>ref</gi> elements (even intermixed) would be valid.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='DEFCONTEI-egXML-em' xml:lang='und' source='#NONE'>
          <content>
            <alternate minOccurs='1' maxOccurs='unbounded'>
              <elementRef key='ptr' />
              <elementRef key='ref' />
            </alternate>
          </content>
        </egXML>
      </p>
        <p>The <gi>sequence</gi>, <gi>alternate</gi>, and <gi>interleave</gi>
      elements may be used in combination with great expressive power. For example, in
      the following example, which might be imagined as a clean
      replacement for the content of the <gi>choice</gi> element, one
      and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or
      <gi>abbr</gi> and <gi>expan</gi> is allowed, in each case only
      in the order specified.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <sequence>
                <elementRef key='sic' />
                <elementRef key='corr' />
              </sequence>
              <sequence>
                <elementRef key='orig' />
                <elementRef key='reg' />
              </sequence>
              <sequence>
                <elementRef key='abbr' />
                <elementRef key='expan' />
              </sequence>
            </alternate>
          </content>
        </egXML>
      In the above example, the alternation of element pairs must be
      encoded in the order specified (for example, <gi>sic</gi> and then
      <gi>corr</gi>). In the next example, which also might be
      imagined as a clean replacement for the content of the
      <gi>choice</gi> element, this restriction is removed. That is,
      one and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or <gi>abbr</gi>
      and <gi>expan</gi> is allowed, but in each case the members
      of the pair may occur in either order.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <interleave>
                <elementRef key='sic' />
                <elementRef key='corr' />
              </interleave>
              <interleave>
                <elementRef key='orig' />
                <elementRef key='reg' />
              </interleave>
              <interleave>
                <elementRef key='abbr' />
                <elementRef key='expan' />
              </interleave>
            </alternate>
          </content>
        </egXML>
      </p>
        <p>This next example, which might be imagined as a
      clean replacement for the content of the <gi>person</gi>
      element, declares that the element must contain one
      <gi>persName</gi> element, either both <gi>birth</gi> and
      <gi>death</gi> elements (in that order) or a single
      <gi>floruit</gi> element, and one <gi>note</gi> element in any
      order:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:lang='und' source='#NONE'>
          <content>
            <interleave>
              <elementRef key='persName' />
              <alternate minOccurs='0' maxOccurs='1'>
                <sequence>
                  <elementRef key='birth' />
                  <elementRef key='death' />
                </sequence>
                <elementRef key='floruit' />
              </alternate>
              <elementRef key='note' />
            </interleave>
          </content>
        </egXML>
      In the following example, which might be imagined as a clean
      replacement for the content of the <gi>address</gi> element, the
      encoder is given a choice of either:
      <list>
          <item>a single <gi>street</gi> followed by a single
        <gi>placeName</gi> followed by a single <gi>postCode</gi>
        followed by an optional <gi>country</gi>, or</item>
          <item>2, 3, or 4
        <gi>addrLine</gi> elements.</item>
        </list>
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='DEFCONTEI-egXML-lm' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <sequence>
                <elementRef key='street' />
                <elementRef key='placeName' />
                <elementRef key='postCode' />
                <elementRef key='country' minOccurs='0' maxOccurs='1' />
              </sequence>
              <elementRef key='addrLine' minOccurs='2' maxOccurs='4' />
            </alternate>
          </content>
        </egXML>
      </p>
        <p>In addition to expressing where certain elements, members of
      a class of elements, or constructs matching a predefined macro
      may occur inside an element, a content model may permit a string
      of zero or more Unicode characters to occur at a certain point
      in the content model. This is indicated by supplying the element
      <gi>textNode</gi> within the <gi>content</gi> element.
      <specList>
          <specDesc key='textNode' />
        </specList>
      If nothing but a <gi>textNode</gi> element is present inside a
      <gi>content</gi> element, valid instances of the element being
      defined may contain a sequence of zero or more Unicode
      characters, but may not contain any elements.<note place='bottom'>This content model is not used very often in the
      TEI scheme. Because only Unicode characters are permitted, there
      is no way to record characters that are not (yet) represented in
      Unicode. Thus in TEI instead of <gi>textNode</gi> we often use a
      reference to <ident type='macro'>macro.xtext</ident> which
      permits both Unicode characters and the <gi>g</gi>
      element.</note></p>
      </div>
      <div xml:id='TDTAGCONT'>
        <head>Defining Content Models: RELAX NG</head>
        <p>Element content models may also be defined using RELAX NG
      patterns. Here is a very simple example
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONT-egXML-sj' xml:lang='und' source='#UND'>
          <content>
            <rng:text />
          </content>
        </egXML>
      The element within whose specification element this
      <gi>content</gi> element appears will have a content model which
      is expressed in RELAX NG as <code>text</code>, using the RELAX
      NG namespace. This model will be copied unchanged to the output
      when RELAX NG schemas are being generated. When an XML DTD is
      being generated, an equivalent declaration (in this case
      <code>(#PCDATA)</code>) will be output.</p>
        <p>Here is a more complex example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONT-egXML-qx' xml:lang='und' source='#UND'>
          <content>
            <rng:group>
              <rng:ref name='fileDesc' />
              <rng:zeroOrMore>
                <rng:ref name='model.teiHeaderPart' />
              </rng:zeroOrMore>
              <rng:optional>
                <rng:ref name='revisionDesc' />
              </rng:optional>
            </rng:group>
          </content>
        </egXML>
         This is the content model for the <gi>teiHeader</gi> element, expressed in the RELAX NG syntax, which
        again is copied unchanged to the output during schema generation. The equivalent DTD notation
        generated from this is <code>(fileDesc, (%model.teiHeaderPart;)*, revisionDesc?)</code>.</p>
        <p>The RELAX NG language does not formally distinguish element names, attribute names, class names, or
        macro names: all names are patterns which are handled in the same way, as the above example shows.
        Within the TEI scheme, however, different naming conventions are used to distinguish amongst the
        objects being named. Unqualified names (<code>fileDesc</code>, <code>revisionDesc</code>) are always
        element names. Names prefixed with <code>model.</code> or <code>att.</code> (e.g. <ident
          type='class'
        >model.teiHeaderPart</ident> and <ident type='class'>att.typed</ident>) are always class names. In
        DTD language, classes are represented by parameter entities (<code>%model.teiHeaderPart;</code> in the
        above example); see further <ptr target='#ST' />.</p>
        <p>The RELAX NG pattern names generated by an ODD processor by default include a special prefix, the
        default value for which is set using the <att>prefix</att> attribute on <gi>schemaSpec</gi>.
        <!--or
<gi>moduleSpec</gi> as appropriate. --> The purpose of this is to ensure that the pattern name
        generated is uniquely identified as belonging to a particular schema, and thus avoid name clashes. For
        example, in a RELAX NG schema combining the TEI element <gi>ident</gi> with another element called
          <gi>ident</gi> from some other vocabulary, the former will be defined by a pattern called
          <code>TEI_ident</code> rather than simply <code>ident</code>. Most of the time, this behaviour is
        entirely transparent to the user; the one occasion when it is not will be where a content model
        (expressed using RELAX NG syntax) needs explicitly to reference either the TEI <gi>ident</gi> or the
        other one. In such a situation, the <att>autoPrefix</att> attribute on <gi>content</gi> may be used.
        For example, suppose that we wish to define a content model for <gi>term</gi> which permits either a
        TEI <gi>ident</gi> or the <gi>ident</gi> defined by some other vocabulary. A suitable content model
        would be generated from the following <gi>content</gi> element:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONT-egXML-ww' xml:lang='und' source='#UND'>
          <content autoPrefix='false'>
            <rng:choice>
              <rng:ref name='TEI_ident' />
              <rng:ref name='ident' />
            </rng:choice>
          </content>
        </egXML>
      </p>
      </div>
    </div>
    <div xml:id='TDTAGCONS'>
      <head>Additional Constraints</head>
      <p>In addition to the <gi>content</gi> element, a set of general <gi>constraintSpec</gi> elements can be
        used to express rules about the validity of an element. Like some other specification elements, they
        are identifiable (using the <att>ident</att> attribute) in order that a TEI customization may
        override, delete, or change them individually. Each <gi>constraintSpec</gi> can be expressed in any
        notation which is found useful; the notation used must be recorded using the <att>scheme</att>
        attribute.</p>
      <p>Schematron is an ISO standard (<ref target='#ISO-19757-3'>ISO/IEC 19757-3:2006</ref>) that defines a
        simple XML vocabulary for an <soCalled>assertion language</soCalled> which provides a powerful way of
        expressing constraints on the content of any XML document in addition to those provided by other
        schema languages. Such constraints can be embedded within a TEI schema specification — including
        a TEI customization specification — using the methods exemplified in this chapter.<note
        place='bottom'
      >Indeed, these <title>Guidelines</title> themselves include many additional constraints
        which are expressed in the ISO Schematron language using this mechanism. A conformant TEI document
        should respect these constraints, although automatic validation of them may not be possible for all
        processors.</note>
        An ODD processor will typically process any <gi>constraintSpec</gi> elements in a TEI
        specification whose <att>scheme</att> attribute indicates that they are expressed in Schematron to
        create an ISO Schematron schema which may be used to validate document instances. The ISO Schematron
        schema may be a free-standing document, or may be embedded in the RELAX NG schema output of the ODD
        processor.</p>
      <p>Constraints are generally used to model local rules which may be outside the scope of the target
        schema language. For example, in earlier versions of these Guidelines several constraints on the usage
        of the attributes of the TEI element <gi>relation</gi> were expressed informally as follows: <q>only
          one of the attributes <att>active</att> and <att>mutual</att> may be supplied; the attribute
          <att>passive</att> may be supplied only if the attribute <att>active</att> is supplied.</q>. In the
        current version of the Guidelines, constraint specifications expressed as Schematron rules have been
        added, as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-ah'>
        <constraintSpec ident='ref-or-key-or-name' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:relation'>
              <sch:assert
                test='@ref or @key or @name'
              >One of the attributes @name, @ref, or @key must be supplied.</sch:assert>
            </sch:rule>
          </constraint>
        </constraintSpec>

        <constraintSpec ident='active-mutual' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:relation'>
              <sch:report
                test='@active and @mutual'
              >Only one of the attributes @active and @mutual may be supplied.</sch:report>
            </sch:rule>
          </constraint>
        </constraintSpec>

        <constraintSpec ident='active-passive' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:relation'>
              <sch:report
                test='@passive and not(@active)'
              >the attribute @passive may be supplied only if the attribute @active is supplied.</sch:report>
            </sch:rule>
          </constraint>
        </constraintSpec>
      </egXML>
      </p>
      <p>Note that the <q>tei:</q> prefix needs to be bound to the TEI
      namespace using the Schematron language <gi scheme='Schematron'>ns</gi> element. This can be done using the
      <gi>constraintDecl</gi> element, which may appear in either the
      <gi>encodingDesc</gi> or <gi>schemaSpec</gi> element. A
      <gi>constraintDecl</gi> contains declarations specific to all
      the <gi>constraintSpec</gi> elements in the current TEI document
      whose <att>scheme</att> matches that of the
      <gi>constraintDecl</gi>.
        <egXML xmlns='http://www.tei-c.org/ns/Examples' source='#NONE'>
        <constraintDecl scheme='schematron' queryBinding='xslt3'>
          <sch:ns prefix='tei' uri='http://www.tei-c.org/ns/1.0' />
          <sch:ns prefix='xi' uri='http://www.w3.org/2001/XInclude' />
          <sch:let
            name='edition'
            value='substring-before( /*/tei:teiHeader//tei:editionStmt/tei:edition/@n, &apos;.&apos;)'
          />
          <sch:let name='uses_old_encoding' value='$edition cast as xs:integer lt 3' />
        </constraintDecl>
      </egXML>
      In this example the Schematron query language binding is set (to
      <val>xslt3</val>) for use by a Schematron processor, two
      namespace prefixes are bound to namespace URIs for later use within
      <gi>constraint</gi> elements, and the
      <code>$uses_old_encoding</code> variable is set (to either
      <code>true()</code> or <code>false()</code>) so that Schematron
      assertions elsewhere in the TEI document can easily test whether
      the edition number of the document being checked is 3 or more. (Presumably
      in this project there are minor encoding differences between the older
      and newer editions which do not merit an entirely different
      schema, but do merit the occasional different constraint.)</p>
      <p>The following two examples are written presuming that the
      <gi>constraintDecl</gi> above is in force, that is that the
      Schematron processor will use an <val>xslt3</val> binding, that
      <q>tei:</q> is bound to the TEI namespace, that <q>xi:</q> is
      bound to the XInclude namespace, and that the variable
      <code>$uses_old_encoding</code> is defined as a boolean. The
      first example models the constraint that a TEI <gi>div</gi> must
      contain either no subdivisions or at least two of them, with the
      added complication that larger subdivisions are provided as
      separate <name>sect<emph>NN</emph>.xml</name> files read in
      using XInclude:
        <egXML xmlns='http://www.tei-c.org/ns/Examples'>
        <constraintSpec ident='subclauses' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:div'>
              <sch:report
                test='count( tei:div | xi:include[ contains( @href, &apos;sect&apos;) ] ) eq 1'
              >If it contains any
                subdivisions, a division must contain at least two of them.</sch:report>
            </sch:rule>
          </constraint>
        </constraintSpec>
      </egXML>
      The second example demonstrates that Schematron rules are also useful
      where an application needs to enforce rules on attribute values,
      in this case checking that various types of <gi>title</gi> are provided
      in the TEI header:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-ew'>
        <constraintSpec ident='introtitle' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:teiHeader'>
              <sch:assert test='tei:fileDesc/tei:titleStmt/tei:title[@type=&apos;introductory&apos;]'>
                  An introductory component of the title is expected.
                </sch:assert>
            </sch:rule>
          </constraint>
        </constraintSpec>
        <constraintSpec ident='maintitle' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:teiHeader[ $uses_old_encoding ]'>
              <sch:assert test='tei:fileDesc/tei:titleStmt/tei:title[@type eq &apos;main&apos;]'>
                  A main title must be supplied.
                </sch:assert>
            </sch:rule>
            <sch:rule context='tei:teiHeader[ not( $uses_old_encoding ) ]'>
              <sch:assert test='tei:fileDesc/tei:titleStmt/tei:title[ not( @type eq &apos;sub&apos; ) ]'>
                  A main title must be supplied.
                </sch:assert>
            </sch:rule>
          </constraint>
        </constraintSpec>
      </egXML>
      </p>
      <p>As a further example, Schematron may be used to enforce rules applicable to a TEI document which is
        going to be rendered into accessible HTML, for example to check that some sort of content is available
        from which the <att scheme='HTML'>alt</att> attribute of an HTML <gi scheme='HTML'>img</gi> can be
        created:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-wn'>
        <constraintSpec ident='alt' scheme='schematron'>
          <constraint>
            <sch:pattern id='altTags'>
              <sch:rule context='tei:figure'>
                <sch:assert test='tei:figDesc or tei:head'>
                    You should provide information in a &lt;figure> from
                    which we can construct an @alt attribute in HTML.
                  </sch:assert>
              </sch:rule>
            </sch:pattern>
          </constraint>
        </constraintSpec>
      </egXML>
         Schematron rules can also be used to enforce other HTML accessibility rules about tables; note here
        the use of a report and an assertion within one pattern:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-ym'>
        <constraintSpec ident='tables' scheme='schematron'>
          <constraint>
            <sch:pattern id='Tables'>
              <sch:rule context='tei:table'>
                <sch:assert
                  test='tei:head'
                >A &lt;table&gt; should have a caption, using a &lt;head&gt; element.</sch:assert>
                <sch:report test='parent::tei:body'>Do not use tables to lay out the document body.</sch:report>
              </sch:rule>
            </sch:pattern>
          </constraint>
        </constraintSpec>
      </egXML>
      </p>
      <p>Constraints can be expressed using any convenient language.
      The following example uses a pattern matching language called
      SPITBOL to express the requirement that title and author should
      be different. 
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-gy'>
        <constraintSpec ident='title_ne_author' scheme='SPITBOL'>
          <constraint> (output = leq(title,author) "title and author cannot be the same") </constraint>
        </constraintSpec>
      </egXML>
        Note that the value of <att>scheme</att> is
        <val>SPITBOL</val>. In order to properly constrain and
        document the values of <att>scheme</att> used in their
        customization file, a project may wish to create a
        customization that (among other things) adds and explains this
        value for use in validating their customization file. Thus
        using schemes other than those provided for by the TEI
        (currently only <val>schematron</val>) may require somewhat
        more effort when creating a customization file. Such private
        schemes will generally be even more problematic on
        implementation of the constraints themselves, as it may
        require significant programming work. The TEI only provides
        this capability for the suggested value
        (<val>schematron</val>).</p>
    </div>
    <div type='div3' xml:id='TDATT'>
      <head>Attribute List Specification</head>
      <p>The <gi>attList</gi> element is used to document information about a collection of attributes, either
        within an <gi>elementSpec</gi>, or within a <gi>classSpec</gi>. An attribute list can be organized
        either as a group of attribute definitions, all of which are understood to be available, or as a
        choice of attribute definitions, of which only one is understood to be available. An attribute list
        may thus contain nested attribute lists.</p>
      <p>The attribute <att>org</att> is used to indicate whether its child <gi>attDef</gi> elements are all
        to be made available, or whether only one of them may be used. For example, the attribute list for the
        element <gi>moduleRef</gi> contains a nested attribute list to indicate that either the
          <att>include</att> or the <att>except</att> attribute may be supplied, but not both:
        <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='TDATT-egXML-op'
        xml:lang='und'
        valid='feasible'
        source='#UND'
      >
        <attList>
          <!-- other attribute definitions here -->
          <attList org='choice'>
            <attDef ident='include'>
              <!-- definition for the include attribute -->
            </attDef>
            <attDef ident='except'>
              <!-- definition for the except attribute -->
            </attDef>
          </attList>
        </attList>
      </egXML>
      </p>
      <p>The <gi>attDef</gi> element is used to document a single attribute, using an appropriate selection
        from the common elements already mentioned and the following <!--which are specific to attributes-->: <specList>
        <specDesc key='attDef' atts='usage' />
        <specDesc key='datatype' atts='minOccurs maxOccurs' />
        <specDesc key='dataRef' />
        <specDesc key='defaultVal' />
        <specDesc key='valDesc' />
        <specDesc key='valList' />
        <specDesc key='valItem' />
      </specList>
      </p>
      <p>The <gi>attList</gi> within an <gi>elementSpec</gi> is used to specify only the attributes which are
        specific to that particular element. Instances of the element may carry other attributes which are
        declared by the classes of which the element is a member. These extra attributes, which are shared by
        other elements, or by all elements, are specified by an <gi>attList</gi> contained within a
          <gi>classSpec</gi> element, as described in section <ptr target='#TDCLA' /> below.</p>
      <div type='div4' xml:id='TD-datatypes'>
        <head>Datatypes</head>
        <p>The <soCalled>datatype</soCalled> (i.e. the kind of value) for an attribute may be specified using
          the elements <gi>datatype</gi> and <gi>dataRef</gi>. A datatype may be defined in any of the
          following three ways: <list>
          <item>by reference to an existing TEI datatype definition, itself defined by a <gi>dataSpec</gi>;</item>
          <item>by use of its name in <ref target='#XSD2'>XML Schema
            Part 2: Datatypes Second Edition</ref>, the widely used
            datatype library maintained by the W3C as part of
            the definition of its schema language;</item>
          <item>by referencing its URI within some other datatype library.</item>
        </list> The TEI defines a number of datatypes, each with an identifier beginning
            <code>teidata.</code>, which are used in preference to the datatypes available natively from a
          target schema such as RELAX NG or W3C Schema since the facilities provided by different schema
          languages vary so widely. The TEI datatypes available are described in section <ptr
          target='#DTYPES'
        /> above. Note that each is, of necessity, mapped eventually to an externally defined datatype such
          as W3C Schema's <ident>text</ident> or <ident>name</ident>, possibly combined to give more
          expressivity, or constrained to a particular defined usage.</p>
        <p>It is possible to reference a W3C schema datatype directly using <att>name</att>. In this case, 
          the child <gi>dataFacet</gi> can be used instead of <att>restriction</att> to set W3C schema compliant 
          restrictions on the datatype. A <gi
        >dataFacet</gi> is particularly useful for restrictions that can be difficult to impose and to read as a 
          regular expression pattern. 
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TD-datatypes-egXML-wq' source='#UND'>
          <dataRef name='decimal'>
            <dataFacet name='maxInclusive' value='360.0' />
            <dataFacet name='minInclusive' value='-360.0' />
          </dataRef>
        </egXML>   
        Note that restrictions are either expressed with <att>restriction</att> or <gi>dataFacet</gi>, never both.</p>
        <p>A datatype may be used to constrain the textual content of
        an element, rather than the value of an attribute. But because
        they are intended for use in defining ranges of attribute
        values, datatypes may not contain elements or attributes.</p>
        <p>The attributes <att>minOccurs</att> and
        <att>maxOccurs</att> are available for the case where an
        attribute may take more than one value of the type
        specified. For example, the <att>columns</att> attribute of
        the <gi>layout</gi> element can have one or two non-negative
        integers as its value:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TD-datatypes-egXML-vm'>
          <attDef ident='columns'>
            <gloss xml:lang='en' versionDate='2007-06-12'>columns</gloss>
            <desc versionDate='2005-01-14' xml:lang='en'>specifies the number of columns per page</desc>
            <datatype minOccurs='1' maxOccurs='2'>
              <dataRef key='teidata.count' />
            </datatype>
            <remarks xml:lang='en' versionDate='2017-07-09'>
              <p>If a single number is given, all pages referenced
                have this number of columns. If two numbers are given,
                the number of columns per page varies between the
                values supplied. Where <att>columns</att> is omitted
                the number is assumed to be <val>1</val>.</p>
            </remarks>
          </attDef>
        </egXML>
           indicating that the <att>target</att> attribute may take any number of values, each being of the
          same datatype, namely the TEI data specification <ident>teidata.pointer</ident>. As is usual in XML,
          multiple values for a single attribute are separated by one or more white space characters. Hence,
          values such as <code>#a #b #c</code> or <code><![CDATA[http://example.org
            http://www.tei-c.org/index.xml]]></code> may be supplied.
          <!-- add discussion of string vs multiple tokens? -->
        </p>
      </div>
      <div type='div4' xml:id='TDATTvs'>
        <head>Value Specification</head>
        <p>The <gi>valDesc</gi> element may be used to describe constraints on data content in an informal
          way: for example
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-hn'>
          <valDesc>must point to another <gi>align</gi>
              element logically preceding this one.</valDesc>
        </egXML>
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-yt'>
          <valDesc>Values should be Library of Congress
              subject headings.</valDesc>
        </egXML>
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-dn'>
          <valDesc>A bookseller's surname, taken from the list
              in <title>Pollard and Redgrave</title></valDesc>
        </egXML>
        </p>
        <p>Constraints expressed in this way are purely documentary; to enforce them, the
            <gi>constraintSpec</gi> element described in section <ptr target='#TDTAGCONS' /> must be used. For
          example, to specify that an imaginary attribute <att scheme='imaginary'>ageAtDeath</att> must take
          positive integer values less than 150, the datatype <ident type='datatype'>teidata.numeric</ident>
          might be used in combination with a <gi>constraintSpec</gi> such as the following:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-ua'>
          <attDef ident='ageAtDeath'>
            <desc>age in years at death</desc>
            <datatype>
              <dataRef key='teidata.count' />
            </datatype>
            <constraintSpec ident='lessThan150' scheme='schematron'>
              <constraint>
                <sch:rule context='@ageAtDeath'>
                  <sch:assert test='. le 150'>Age at death must be an integer less than 150.</sch:assert>
                </sch:rule>
              </constraint>
            </constraintSpec>
          </attDef>
        </egXML>
        </p>
        <p>The elements <gi>altIdent</gi>, <gi>equiv</gi>, <gi>gloss</gi> and <gi>desc</gi> may all be used in
          the same way as they are elsewhere to describe fully the meaning of a coded value, as in the
          following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-do'>
          <valItem ident='dub'>
            <altIdent xml:lang='fr'>dou</altIdent>
            <equiv name='unknown' />
            <gloss>dubious</gloss>
            <desc>used when the application of this element is doubtful or uncertain</desc>
          </valItem>
        </egXML>
        </p>
        <p>Where all the possible values for an attribute can be enumerated, the datatype
            <ident>teidata.enumerated</ident> should be used, together with a <gi>valList</gi> element
          specifying the values and their significance, as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-iy'>
          <valList type='closed'>
            <valItem ident='req'>
              <gloss>required</gloss>
            </valItem>
            <valItem ident='rec'>
              <gloss>recommended</gloss>
            </valItem>
            <valItem ident='opt'>
              <gloss>optional</gloss>
            </valItem>
          </valList>
        </egXML>
           Note the use of the <gi>gloss</gi> element here to explain the otherwise less than obvious meaning
          of the codes used for these values. Since this value list specifies that it is of type
            <val>closed</val>, only the values enumerated are legal, and an ODD processor will typically
          enforce these constraints in the schema fragment generated.</p>
        <p>The <gi>valList</gi> element can also be used to provide illustrative examples of the kinds of
          values expected without listing all of them. In such cases the <att>type</att> attribute will have
          the value <val>open</val>, as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-bx'>
          <attDef ident='type' usage='opt'>
            <desc versionDate='2005-01-14' xml:lang='en'>characterizes the movement, for example as an
                entrance or exit.</desc>
            <desc versionDate='2007-12-20' xml:lang='ko'>예를 들어 입장 또는 퇴장과 같은, 이동의 특성을 기술한다.</desc>
            <datatype>
              <dataRef key='teidata.enumerated' />
            </datatype>
            <valList type='open'>
              <valItem ident='entrance'>
                <desc versionDate='2007-06-27' xml:lang='en'>character is entering the stage.</desc>
                <desc versionDate='2007-12-20' xml:lang='ko'>등장인물이 무대에 등장하고 있다.</desc>
              </valItem>
              <valItem ident='exit'>
                <desc versionDate='2007-06-27' xml:lang='en'>character is exiting the stage.</desc>
                <desc versionDate='2007-12-20' xml:lang='ko'>등장인물이 무대에서 퇴장하고 있다.</desc>
              </valItem>
              <valItem ident='onStage'>
                <desc versionDate='2007-07-04' xml:lang='en'>character moves on stage</desc>
                <desc versionDate='2007-12-20' xml:lang='ko'>등장인물이 무대에서 이동한다.</desc>
              </valItem>
            </valList>
          </attDef>
        </egXML>
           The datatype will be <ident type='datatype'>teidata.enumerated</ident> in either case.</p>
        <p>The <gi>valList</gi> or <gi>dataRef</gi> elements may also be used (as a child of the
            <gi>content</gi> element) to put constraints on the permitted content of an element, as noted at
            <ptr target='#TDTAGCONT' />. This use is not however supported by all schema languages, and is
          therefore not recommended if support for non-RELAX NG systems is a consideration.</p>
      </div>
      <!-- removed this section since it adds little to the existing examples, and we are likely to change list/@type values in the near future. removed discussion of alternated attributes also since it would be better done in pure ODD -->
      <!-- div type="div4" xml:id="TDATTex"><head>Examples</head>
<p>The following <gi>attList</gi> demonstrates some of the
possibilities; for more detailed examples, consult the tagged version of
the reference material in these Guidelines.

<egXML xmlns="http://www.tei-c.org/ns/Examples"><attList>
    <attDef ident="type">
      <desc>describes the form of the list.</desc>
      <datatype><rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/></datatype>
      <defaultVal>simple</defaultVal>
      <valList type="semi">
        <valItem ident="ordered">
          <desc>list items are numbered or lettered. </desc>
        </valItem>
        <valItem ident="bulleted">
          <desc>list items are marked with a bullet or other 
                 typographic device. </desc>
        </valItem>
        <valItem ident="simple">
          <desc>list items are not numbered or bulleted.</desc>
        </valItem>
        <valItem ident="gloss">
          <desc>each list item glosses some term or
            concept, which is given by a label element preceding
           the list item.</desc>
        </valItem>
      </valList>
      <remarks>
        <p>The formal syntax of the element declarations allows
        <gi>label</gi> tags to be omitted from lists tagged <tag>list
        type="gloss"</tag>; this is however a semantic error.</p>
      </remarks>
    </attDef>
  </attList> </egXML>
 </p>
<p>In the following example, the <att>org</att> attribute is used to
indicate that instances of the element concerned may bear either a
<att scheme="imaginary">bar</att> attribute or a <att
scheme="imaginary">baz</att> attribute, but not both. The <att
scheme="imaginary">bax</att> attribute is always available: <egXML xml:lang="und"
xmlns="http://www.tei-c.org/ns/Examples"><attList>
<attDef ident="bax">
  <datatype>
    <rng:text/>
  </datatype>
 
</attDef>
<attList org="choice">
<attDef ident="bar">
  <datatype>
    <rng:text/>
  </datatype>

</attDef>
<attDef ident="baz">
  <datatype>
    <rng:text/>
  </datatype>
  
</attDef>
</attList>  
</attList>
</egXML>
</p>
</div-->
    </div>
    <div xml:id='TDPM'>
      <head>Processing Models</head>
      <p>As far as possible, the TEI defines elements and their attributes in a way which is entirely
        independent of their subsequent processing, since its intention is to maximize the reusability of
        encoded documents and their use in multiple contexts. Nevertheless, it can be very useful to specify
        one or more possible models for such processing, both to clarify the intentions of the encoder, and to
        provide default behaviours for a software engineer to implement when documents conforming to a
        particular TEI customization are processed. To that end, the following elements may be used to
        document one or more <term>processing models</term> for a given element. <specList>
        <specDesc key='model' />
        <specDesc key='modelGrp' />
        <specDesc key='modelSequence' />
      </specList>
      </p>
      <p>One or more of these elements may appear directly within an element specification to define the
        processing anticipated for that element, more specifically how it should be processed to produce the
        kind of output indicated by the <att>output</att> attribute. Where multiple such elements appear
        directly within an <gi>elementSpec</gi>, they are understood to document mutually exclusive processing
        models, possibly for different outputs or applicable in different contexts. Alternatively, the
          <gi>modelGrp</gi> element may be used to group alternative <gi>model</gi> elements intended for a
        single kind of output. The <gi>modelSequence</gi> element is provided for the case where a sequence of
        models is to be processed, functioning as a single unit.</p>
      <p>A processing model suggests how a given element may be transformed to produce one or more outputs.
        The model is expressed in terms of <term>behaviours</term> and <term>parameters</term>, using
        high-level formatting concepts familiar to software engineers and web designers, such as
          <soCalled>block</soCalled> or <soCalled>inline</soCalled>. As such, it has a different purpose from
        existing TEI mechanisms for documenting the appearance of source materials, such as the global
        attributes <att>rend</att>, <att>rendition</att> and <att>style</att>, described in sections <ptr
        target='#HD57-1'
      /> and <ptr target='#COHQW' />. It does not necessarily describe anything present in
        the original source, nor does it necessarily represent its original structure or semantics. A
        processing model is a template description, which may be used to simplify the task of producing or
        customizing the stylesheets needed by a formatting engine or any other form of processor.</p>
      <div type='div3' xml:id='TDPMPM'>
        <head>The TEI processing model</head>
        <p>The <gi>model</gi> element is used to document the processing model intended for a particular
          element in an abstract manner, independently of its implementation in whatever processing language
          is chosen. This is achieved by means of the following attributes and elements: <specList>
          <specDesc key='model' atts='predicate behaviour output useSourceRendition cssClass' />
          <specDesc key='outputRendition' atts='scope' />
        </specList> The mandatory <att>behaviour</att> attribute defines in broad terms how an element
          should be processed, for example as a block or as an inline element. The optional
            <att>predicate</att> attribute may be used to specify a subset of contexts in which this model
          should be applicable: for example, an element might be treated as a block element in some contexts,
          but not in others. The <att>output</att> attribute supplies a name for the output for which this
          model is intended, for example for screen display, for a printed reading copy, for a scholarly
          publication, etc. The way in which an element should be rendered is declared independently of its
          behaviour, using either the attribute <att>useSourceRendition</att> or the element
            <gi>outputRendition</gi>. These Guidelines recommend that <gi>outputRendition</gi> be expressed
          using the W3C Cascading Stylesheet Language (CSS), but other possibilities are not excluded. The
          particular language used may be documented by means of the <gi>styleDefDecl</gi> element described
          in <ptr target='#HD57-1a' />. <!-- version? reference ? -->
        </p>
      </div>
      <div type='div3' xml:id='TDPMOR'>
        <head>Output Rendition </head>
        <p>Here is a simple example of a processing model which might be included in the specification for an
          element such as <gi>hi</gi> or <gi>foreign</gi>. The intent is that these elements should be
          presented inline using an italic font.
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-xq'>
          <model behaviour='inline'>
            <outputRendition>font-style: italic;</outputRendition>
          </model>
        </egXML>
           If the <gi>rendition</gi> element, or the attributes <att>style</att>, <att>rend</att>, or
            <att>rendition</att> have already been used in the source document to indicate elements that were
          originally rendered in italic, and we wish simply to follow this in our processing, then there is no
          need to include an <gi>outputRendition</gi> element, and the attribute <att>useSourceRendition</att>
          could be used as follows:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-su' source='#UND'>
          <model behaviour='inline' useSourceRendition='true' />
        </egXML>
           Any rendition information present in the source document will be ignored unless the
            <att>useSourceRendition</att> attribute has the value <val>true</val>. If that is the case, then
          such information will be combined with any rendition information supplied by the
            <gi>outputRendition</gi> element. For example, using CSS, an element which appears in the source
          as follows
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-zu'>
          <hi style='font-weight:bold;'>this is in bold</hi>
        </egXML>
           would appear in bold and italic if processed by the following model
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-tr'>
          <model behaviour='inline' useSourceRendition='true'>
            <outputRendition>font-style: italic;</outputRendition>
          </model>
        </egXML>
        </p>
      </div>
      <div type='div3' xml:id='TDPMCC'>
        <head>CSS Class</head>
        <p>In a typical workflow processing TEI documents for display on the web, a system designer will often
          wish to use an externally defined CSS stylesheet. The <att>cssClass</att> attribute simplifies the
          task of maintaining compatibility amongst the possibly many applications using such a stylesheet and
          also enables a TEI application to specify the names of classes to be used for particular processing
          models. For example, supposing that the associated CSS stylesheet includes a CSS class called
            <ident>labeled-list</ident>, the following processing model might be used to request it be used
          for <gi>list</gi> elements containing a child <gi>label</gi> element:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMCC-egXML-pr' source='#UND'>
          <elementSpec ident='list' mode='change'>
            <model predicate='label' behaviour='list' cssClass='labeled-list'>
              <!-- ... -->
            </model>
          </elementSpec>
        </egXML>
        </p>
        <p>In the following example, a table will be formatted using renditional information provided in the
          source if that is available, or by an external stylesheet, using one of the CSS classes specified,
          if it is not:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMCC-egXML-zu' source='#UND'>
          <elementSpec mode='change' ident='table'>
            <!-- Preserve original rendition for tables which contain @rendition hints -->
            <model predicate='.//row/@rendition or .//cell/@rendition' behaviour='table' useSourceRendition='true' />
            <!-- Use bootstrap for default table styling -->
            <model behaviour='table' useSourceRendition='true' cssClass='table table-hover table-bordered' />
          </elementSpec>
        </egXML>
        </p>
        <p>As discussed further below, the input data available to a processing model is by default the
          content of the element being processed, together with its child nodes.</p>
        <!--  <p> From a workflow point of view, a web designer would usually prepare external CSS to
          style HTML output. To provide means to specify persistent class names that can be reused
          across models and for both static and dynamic content in a consistent way, a
            <att>cssClass</att> attribute is available on a <gi>model</gi>. Value passed via
            <att>cssClass</att> should contain a name, or multiple names, of CSS classes to be
          passed through to the output. It is understood that definitions for these class names will
          be provided in an external stylesheet.-->
        <!-- Just imagine you have to tell your designer to adjust all his neatly organised stuff to the arbitrary, non-telling class names produced by the PM.
          to specify persistent and human/designer-friendly class names to be passed through to the output
          the intention that designer can specify necessary styling in static css
          Also, in a real-world app you'll have a mix of static and dynamic content, and you want to reuse your classes for both in a consistent way.
           -->
        <!-- Here is an example of a processing model for table elements using <att>cssClass</att>. The
          intent is that if there are informations on source formatting preserved in
            <att>rendition</att> attributes on table rows or cells, these should be applied, but
          otherwise classes from Bootstrap framework should be used to provide pretty formatting for
          tables. <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec mode="change" ident="table">
              <!-\- Preserve original rendition for tables which contain @rendition hints -\->
              <model predicate=".//row/@rendition or .//cell/@rendition" behaviour="table"
                useSourceRendition="true"/>
              <!-\- Use bootstrap for default table styling -\->
              <model behaviour="table" useSourceRendition="true"
                cssClass="table table-hover table-bordered"/>
            </elementSpec>
          </egXML>
        </p>-->
      </div>
      <div type='div3' xml:id='TDPMMC'>
        <head>Model Contexts and Outputs</head>
        <p>Sometimes different processing models are required for the same element in different contexts. For
          example, we may wish to process the <gi>quote</gi> element as an inline italic element when it
          appears inside a <gi>p</gi> element, but as an indented block when it appears elsewhere. To achieve
          this, we need to change the specification for the <gi>quote</gi> element to include two
            <gi>model</gi> elements as follows:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMC-egXML-aq'>
          <elementSpec ident='quote' mode='change'>
            <model predicate='ancestor::p' behaviour='inline'>
              <outputRendition>font-style: italic;</outputRendition>
            </model>
            <model behaviour='block'>
              <outputRendition>left-margin: 2em;</outputRendition>
            </model>
          </elementSpec>
        </egXML>
           As noted above, these two models are mutually exclusive. The first processing model will be used
          only for <gi>quote</gi> elements which match the XPath expression given as value for the
            <att>predicate</att> attribute. All other element occurrences will use the second processing
          model.</p>
        <p>When, as here, multiple behaviours are required for the same element, it will often be the case
          that the appropriate processing will depend on the context. It may however be the case that the
          choice of an appropriate model will be made on the basis of the intended output. For example, we
          might wish to define quite different behaviours when a document is to be displayed on a mobile
          device and when it is to be displayed on a desktop screen. Different behaviours again might be
          specified for a print version intended for the general reader, and for a print version aimed at the
          technical specialist.</p>
        <p>The <gi>modelGrp</gi> element can be used to group together all the processing models which have in
          common a particular intended output, as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMC-egXML-cj'>
          <modelGrp output='mobile'>
            <model behaviour='inline' predicate='@rend=&apos;inline&apos;'>
              <outputRendition>font-size: 7pt;</outputRendition>
            </model>
            <model behaviour='block' predicate='@rend=&apos;block&apos;'>
              <outputRendition>text-color: red;</outputRendition>
            </model>
          </modelGrp>
          <modelGrp output='print'>
            <model behaviour='inline' predicate='@rend=&apos;inline&apos;'>
              <outputRendition>font-size: 12pt;</outputRendition>
            </model>
            <model behaviour='block' useSourceRendition='true' predicate='@rend=&apos;block&apos;'>
              <outputRendition>text-align: center;</outputRendition>
            </model>
          </modelGrp>
        </egXML>
        </p>
      </div>
      <div type='div3' xml:id='TDPMMB'>
        <head>Behaviours and their parameters</head>
        <p>In the examples above we have used without explanation or definition two simple
            <term>behaviours</term>: <ident>inline</ident> and <ident>block</ident>, but many other behaviours
          are possible. A list of recommended behaviour names forms part of the specification for the element
            <gi>model</gi>. A processing model can specify any named behaviour, some of which have additional
            <term>parameters</term>. The <ident>parameters</ident> of a <ident>behaviour</ident> resemble the
          arguments of a function in many programming languages: they provide names which can be used to
          distinguish particular parts of the input data available to the process used to implement the
          behaviour in question.</p>
        <p>The following elements are used to represent and to define parameters: <specList>
          <specDesc key='param' atts='name' />
          <specDesc key='paramList' />
          <specDesc key='paramSpec' />
        </specList></p>
        <p>By default, a processor implementing the TEI processing model for a particular element has
          available to it as input data the content of the element itself, and all of its children. One or
          more <gi>param</gi> elements may be supplied within a <gi>model</gi> element to specify
            <term>parameters</term> which modify this, either by selecting particular parts of the default
          input data, or by selecting data which would not otherwise be available. In either case, the value
          supplied for the parameter is given as an XPath expression, evaluated with respect to the element
          node being processed. An arbitrary name (defined in the corresponding <gi>paramSpec</gi>) is also
          supplied to a processor to identify each parameter.</p>
        <p>For example, an element such as the TEI <gi>ref</gi> element will probably be associated with a
          processing model which treats it as a hyperlink. But a hyperlink (in most implementations) often has
          two associated pieces of information: the address indicated, and some textual content serving to
          label the link . In HTML, the former is provided as value of the <att scheme='HTML'>href</att>
          element, and the latter by the content of an <gi scheme='HTML'>a</gi> element. In the following
          processing model we define a behaviour called <ident>link</ident>, which will use whatever is
          indicated by the parameter called <ident>uri</ident>
          <!--, and the latter by a parameter
          called <ident>content</ident>, both of which are -->
          to provide the former, while the latter is provided by the content of the <gi>ref</gi> element itself:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-uz' source='#UND'>
          <elementSpec ident='ref' mode='add'>
            <model behaviour='link'>
              <param name='uri' value='@target' />
              <param name='content' value='.' />
            </model>
          </elementSpec>
        </egXML>
           The <att>value</att> attribute of a <gi>param</gi> element supplies an XPath expression that
          indicates where the required value may be found. The context for this XPath is the element which is
          being processed; hence in this example, the <ident>uri</ident> parameter takes the value of the
            <att>target</att> attribute on the <gi>ref</gi> element being processed. The <ident>content</ident>
          parameter indicates that the content of that <gi
        >ref</gi> element should be provided as its value. (This parameter is not
          strictly necessary, since by default the whole content of the element being processed is always available to a processor, but
          supplying it in this way makes the procedure more explicit).
       </p>
        <p>All the parameters available for a given behaviour are defined as a part of the definition of the
          behaviour itself, as further discussed in section <ptr target='#TDPMDEF' /> below.</p>
        <p>As a further example, the TEI <gi>choice</gi> element requires a different behaviour for which the
          name <ident>alternate</ident> is proposed as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-kh' source='#UND'>
          <elementSpec ident='choice' mode='change'>
            <model predicate='sic and corr' behaviour='alternate'>
              <param name='default' value='corr' />
              <param name='alternate' value='sic' />
            </model>
          </elementSpec>
        </egXML>
         The processing model shown here will be selected for processing a <gi>choice</gi> element which has both <gi
        >sic</gi> and <gi>corr</gi> child elements.
          The names <ident>default</ident> and <ident>alternate</ident> here are provided for convenience.
          The  <ident>default</ident> parameter provides the value of the child <gi>corr</gi> element, and the <ident
        >alternate</ident> 
            parameter will provide that of the child <gi>sic</gi> elements. If neither <gi
        >param</gi> element was supplied, both elements would
            still be available to an application, but the application would need to distinguish them for itself.
        </p>
        <p>A <gi>choice</gi> element might contain multiple corrections, each with differing values for their
            <att>cert</att> attribute. In the following processing model, we will accept as value of the <ident
        >default</ident> attribute only
            those child <gi>corr</gi> elements which have a value <val>high</val> for that attribute:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-db' source='#UND'>
          <elementSpec ident='choice' mode='change'>
            <model predicate='sic and corr' behaviour='alternate'>
              <param name='default' value='corr[@cert=&apos;high&apos;]' />
              <param name='alternate' value='sic' />
            </model>
          </elementSpec>
        </egXML>
        </p>
        <p>A <gi>choice</gi> element might contain several different pairs of alternate elements (<gi>abbr</gi>
          and <gi>expan</gi>, <gi>orig</gi> and <gi>reg</gi>, etc.) We might wish to group together a set of
          processing models for these, for example to determine which of the possible alternatives is
          displayed by default whenever a <gi>choice</gi> element is processed for output to the web:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-it' source='#UND'>
          <elementSpec ident='choice' mode='change'>
            <modelGrp output='web'>
              <model predicate='sic and corr' behaviour='alternate'>
                <param name='default' value='corr[@cert=&apos;high&apos;]' />
                <param name='alternate' value='sic' />
              </model>
              <model predicate='abbr and expan' behaviour='alternate'>
                <param name='default' value='expan[1]' />
                <param name='alternate' value='abbr' />
              </model>
              <model predicate='orig and reg' behaviour='alternate'>
                <param name='default' value='reg' />
                <param name='alternate' value='orig' />
              </model>
            </modelGrp>
          </elementSpec>
        </egXML>
        </p>
        <p>If nothing matches the XPath defining the value of a particular parameter (e.g. if in the above
          example there is no correction with <att>cert</att>=<val>high</val>) then the <ident>default</ident>
          parameter has no value. It is left to implementors to determine how null-valued parameters should be
          processed.</p>
      </div>
      <div type='div3' xml:id='TDPMOU'>
        <head>Outputs</head>
        <p>As noted above, the <att>output</att> attribute is used to associate particular processing models
          with a specific type of output. The following example documents a range of processing intentions for
          the <gi>date</gi> element, intended to cope with at least the following three situations:</p>
        <list rend='numbered'>
          <item>there is text inside the element, and the output is print; </item>
          <item>there is no text inside the element but there is a <att>when</att> attribute, and the output
            is print; </item>
          <item>there is a <att>when</att> attribute, there is text inside the element, and the output is
            web</item>
        </list>
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOU-egXML-pf' source='#UND'>
          <elementSpec ident='date' mode='change'>
            <modelGrp output='print'>
              <model predicate='text()' behaviour='inline' />
              <model predicate='@when and not(text())' behaviour='inline'>
                <param name='content' value='@when' />
              </model>
            </modelGrp>
            <model output='web' predicate='@when' behaviour='alternate'>
              <param name='default' value='.' />
              <param name='alternate' value='@when' />
            </model>
          </elementSpec>
        </egXML>
        <p>For output to print we supply two processing models, one for the simplest case where the content of
          the <gi>date</gi> is to be treated as an inline element, and the other for the case where there is
          no content and the value of the <att>when</att> attribute is to be used in its place. This is
          specified by a parameter, called <ident>content</ident> in this example. For output to web, we use
          the <ident>alternate</ident> behaviour discussed in the previous section to indicate that by default
          the content of the element will be used, while retaining access to the value of the <att>when</att>
          attribute, this time via a parameter called <ident>alternate</ident>.</p>
      </div>
      <div xml:id='TDPMMS'>
        <head>Model sequence</head>
        <p> As well as being combined to form model groups, several models may be combined to form a
            <term>model sequence</term>. All of the individual components of a model sequence are understood
          to be applied, rather than considered to be mutually exclusive alternatives. For example, we might
          wish to define two different behaviours for a <gi>note</gi> element: the inline behaviour should be
          used to display the value of the note number (given by its <att>n</att> attribute), while a
          different behaviour (here called <ident>footnote</ident>) should be used to display the content of
          the element at a specified place, given by the parameter <ident>place</ident>. Because both of these
          actions are required, the two models are grouped by a <gi>modelSequence</gi> element:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMS-egXML-ym' source='#UND'>
          <elementSpec ident='note' mode='change'>
            <modelSequence output='print'>
              <model behaviour='inline'>
                <param name='content' value='@n' />
              </model>
              <model behaviour='footnote'>
                <param name='place' value='&apos;foot&apos;' />
              </model>
            </modelSequence>
          </elementSpec>
        </egXML>
        </p>
        <p>The value of the parameter called <ident>place</ident> above is an XPath expression supplying an
          arbitrary string (<q>foot</q>), which is therefore quoted. It is left to implementors to validate or
          constrain the possible values for such expressions.</p>
      </div>
      <!-- another example would be nice -->
      <div xml:id='TDPMDEF'>
        <head>Defining a processing model</head>
        <p>The processing model for an element is defined using some combination of <gi>model</gi>,
            <gi>modelSequence</gi>, or <gi>modelGrp</gi> elements within the <gi
        >elementSpec</gi> element containing its specification.
          The processing to be carried out is defined by means of the behaviour specified for each
            <gi>model</gi> element, possibly supplying specified values for a number of named parameters. The
          parameters available for a given behaviour are specified using a number of <gi>param</gi> elements
          grouped together in a <gi>paramList</gi> element. This <gi>paramList</gi> is supplied within the
            <gi>valItem</gi> used to document and name the behaviour. Here for example is the <gi>valItem</gi>
          which defines the <ident>link</ident> behaviour presented above:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMDEF-egXML-jc'>
          <valItem ident='link'>
            <desc>create a hyperlink</desc>
            <paramList>
              <paramSpec ident='content'>
                <desc>supplies the location of some content describing the link</desc>
              </paramSpec>
              <paramSpec ident='uri'>
                <desc>supplies the location of the intended hyperlink</desc>
              </paramSpec>
            </paramList>
          </valItem>
        </egXML>
        </p>
        <p>Similarly the <gi>valItem</gi> which defines the behaviour named <ident
        >alternate</ident> includes specifications for two
          parameters: one also called <ident>alternate</ident> and the other called <ident>default</ident>
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMDEF-egXML-uc'>
          <valItem ident='alternate'>
            <desc versionDate='2015-08-21' xml:lang='en'>support display of alternative visualisations, for
                example by displaying the preferred content, by displaying both in parallel, or by toggling
                between the two.</desc>
            <paramList>
              <paramSpec ident='default'>
                <desc versionDate='2015-08-21' xml:lang='en'>supplies the location of the preferred
                    content</desc>
              </paramSpec>
              <paramSpec ident='alternate'>
                <desc versionDate='2015-08-21' xml:lang='en'>supplies the location of the alternative
                    content</desc>
              </paramSpec>
            </paramList>
          </valItem>
        </egXML>
        </p>
        <p>The suggested behaviours provided by the <gi>model</gi> element are informally defined using
          commonly understood terminology, but specific details of how they should be implemented are left to
          the implementor. Such decisions may vary greatly depending on the kind of processing environment,
          the kind of output envisaged, etc. The intention is to reduce as far as possible any requirement for
          the implementor to be aware of TEI-specific rules, and to maximize the ability of the ODD to express
          processing intentions without fully specifying an implementation.</p>
      </div>
      <div type='div3' xml:id='TDPMIP'>
        <head>Implementation of Processing Models</head>
        <p>As elsewhere in these Guidelines, the recommendations of this section are intended to be
          implementation-agnostic, not favouring any particular implementation method or technology. An
          implementor may choose, for example, whether to pre-process processing model specifications into a
          free standing <soCalled>pipeline</soCalled>, or to extract and process them dynamically during
          document processing. However, although implementors are generally free to interpret the processing
          model documentation according to their own requirements, some general assumptions underlie the
          recommendations made here: <list>
          <item>If a <gi>model</gi> element has no child <gi>param</gi> elements, the action specified by
              its behaviour should be applied to the whole element node concerned, including its child nodes
              of whatever type. If that behaviour requires distinguishing particular parts of the input, an
              implementation may choose either to make those distinctions itself, or to raise an error.</item>
          <item>If a <gi>model</gi> element has no <att>predicate</att> or <att>output</att> attribute then
              it is assumed to apply to all instances of the element defined in its parent
                <gi>elementSpec</gi> for all outputs. Otherwise its applicability depends on these
              attributes.</item>
          <item>Only one of the <gi
          >model</gi>s is to be applied for a particular instance of the element, except when they appear
              within a <gi>modelSequence</gi>
            </item>
          <item>A <soCalled
          >matching</soCalled> model is one where the element to be processed satisfies the XPath in the 
              <att>predicate</att> attribute of the <gi>model</gi> or <gi>modelSequence</gi> and the current 
              output method matches the method specified in the <att>output</att> attribute of the <gi>model</gi>, 
              <gi>modelSequence</gi>, or a containing <gi>modelGrp</gi>. A <gi>model</gi> or <gi>modelSequence</gi> 
              without a <att>predicate</att> always matches the element to be processed. A <gi>model</gi>, 
              <gi>modelGrp</gi>, or <gi>modelSequence</gi> without an <att
          >output</att> attribute matches any output method.</item>
          <item>Processing Model implementations must execute only the first matching <gi>model</gi> or 
              <gi>modelSequence</gi> in document order.</item>
          <item>If there are two or more <gi>model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att>output</att> attributes then the implementation should choose the
                <gi>model</gi> appropriate to the desired output. </item>
          <item>If there are two or more <gi>model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att>predicate</att> attributes then the implementation should choose the
                <gi>model</gi> whose <att>predicate</att> provides the most specific context (where
                <term>specific</term> is understood in the same way as in XSLT) <!-- need reference -->
            </item>
        </list> In the following example, which shows part of the element specification for the <gi>head</gi>
          element, there are two <gi>model</gi> elements, one with and one without a <att>predicate</att>
          attribute:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMIP-egXML-yn'>
          <model behaviour='inline' predicate='parent::list'>
            <desc versionDate='2015-03-02' xml:lang='en'>Model for list headings</desc>
            <!-- ... -->
          </model>
          <model behaviour='heading'>
            <desc versionDate='2016-03-02' xml:lang='en'>Default model for all headings.</desc>
            <!-- ... -->
          </model>
        </egXML>
          In this example, an implementation should use the first processing model only for <gi>head</gi>
          elements with a <gi>list</gi> element as parent; for all other <gi>head</gi> elements, the second
          processing model should be used.</p>
        <!--<p> Where the models are only distinguished by the <att>output</att> attribute, then the
          taret form of output should determine which <gi>model</gi> element is applicable. In the
          case of truly ambiguous rules, the implemntation is left to decide how to process these.
          To be clear, two <gi>model</gi> elements inside an <gi>elementSpec</gi> for the
            <gi>head</gi> element with no distinguishing <att>output</att> or <att>predicate</att>
          attributes are not necessarily an error, though an implementation may decide to treat it
          as such.</p>
        <p>This lightly specified implementation model should be interpreted as broadly similar to
          the processing model for XSLT.</p>
-->
        <!-- deleted the foregoing since it repeats points already made-->
        <specGrp xml:id='TDSG6' n='Elements for documenting processing models'>
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/model.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/modelSequence.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/modelGrp.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/outputRendition.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/paramList.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/paramSpec.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/param.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/att.predicate.xml' />
        </specGrp>
      </div>
    </div>
  </div>
  <div type='div3' xml:id='TDCLA'>
    <head>Class Specifications</head>
    <p>The element <gi>classSpec</gi> is used to document either an <term>attribute class</term> or a
        <soCalled>model class</soCalled>, as defined in section <ptr target='#STEC' />. A corresponding
        <gi>classRef</gi> element may be used to select a specific named class from those available. <specList>
      <specDesc key='classSpec' atts='type ' />
      <specDesc key='classRef' atts='expand' />
      <specDesc key='attList' atts='org' />
    </specList>
    </p>
    <p>A model class specification does not list all of its members. Instead, its members declare that they
      belong to it by means of a <gi>classes</gi> element contained within the relevant <gi>elementSpec</gi>.
      This will contain a <gi>memberOf</gi> element for each class of which the relevant element is a member,
      supplying the name of the relevant class. For example, the <gi>elementSpec</gi> for the element
        <gi>hi</gi> contains the following:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-cb' xml:lang='und' source='#UND'>
      <classes>
        <memberOf key='model.hiLike' />
      </classes>
    </egXML>
       This indicates that the <gi>hi</gi> element is a member of the class with identifier <ident
      type='class'
    >model.hiLike</ident>. The <gi>classSpec</gi> element that documents this class contains
      the following declarations:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-sy'>
      <classSpec type='model' ident='model.hiLike'>
        <desc>groups phrase-level elements related to highlighting that have no specific semantics </desc>
        <classes>
          <memberOf key='model.highlighted' />
        </classes>
      </classSpec>
    </egXML>
       which indicate that the class <ident type='class'>model.hiLike</ident> is actually a member (or
      subclass) of the class <ident type='class'>model.highlighted</ident>.</p>
    <p>The function of a model class declaration is to provide another way of referring to a group of
      elements. It does not confer any other properties on the elements which constitute its membership.</p>
    <p>The attribute <att>type</att> is used to distinguish between <soCalled>model</soCalled> and
        <soCalled>attribute</soCalled> classes. In the case of attribute classes, the attributes provided by
      membership in the class are documented by an <gi>attList</gi> element contained within the
        <gi>classSpec</gi>. In the case of model classes, no further information is needed to define the class
      beyond its description, its identifier, and optionally any classes of which it is a member.</p>
    <p>When a model class is referenced in the content model of an element (i.e. by means of a
        <gi>classRef</gi> element within the <gi>content</gi> of an <gi>elementSpec</gi>), its meaning will
      depend on the value of its <att>expand</att> attribute.</p>
    <p>If this attribute is not specified, the <gi>classRef</gi> is interpreted to mean an alternated list of
      all the current members of the class named. For example, suppose that the members of the class <ident
      type='class'
    >model.hiLike</ident> are elements <gi>hi</gi>, <gi scheme='imaginary'>it</gi>, and <gi
      scheme='imaginary'
    >bo</gi>. Then a content model such as
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-cr' xml:lang='und' source='#UND'>
      <content>
        <classRef key='model.hiLike' />
      </content>
    </egXML>
      would be equivalent to the explicit content model:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-bz' xml:lang='und' source='#UND'>
      <content>
        <alternate>
          <elementRef key='hi' />
          <elementRef key='it' />
          <elementRef key='bo' />
        </alternate>
      </content>
    </egXML>
      (or, to use RELAX NG compact syntax,
      <code>( hi | it | bo )</code>).
      However, a content model of <code><![CDATA[<classRef
      expand="sequence"/>]]></code> would be equivalent to the
      following explicit content model:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-zi' xml:lang='und' source='#UND'>
      <content>
        <sequence>
          <elementRef key='hi' />
          <elementRef key='it' />
          <elementRef key='bo' />
        </sequence>
      </content>
    </egXML>
      (or, in RELAX NG compact syntax,
    <code>( hi, it, bo )</code>).</p>
    <!-- <p>The following suffixes, appended with an underscore, can be given to a class name when it is referenced in a
        content model: <list type="gloss">
          <label>alternation</label>
          <item>members of the class are alternatives</item>
          <label>sequence</label>
          <item>members of the class are to be provided in sequence</item>
          <label>sequenceOptional</label>
          <item>members of the class may be provided, in sequence, but are optional</item>
          <label>sequenceOptionalRepeatable</label>
          <item>members of the class may be provided one or more times, in sequence, but are optional</item>
          <label>sequenceRepeatable</label>
          <item>members of the class must be provided one or more times, in sequence</item>
        </list>
      </p>
      <p>Thus a reference to <ident type="class">model.hiLike_sequenceOptional</ident> in a content model would be
        equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:optional>
              <rng:ref name="hi"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="it"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="bo"/>
            </rng:optional>
          </rng:zeroOrMore></egXML> A reference to <ident type="class">model.hiLike_sequenceRepeatable</ident> would
        however be equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:oneOrMore>
              <rng:ref name="hi"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="it"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="bo"/>
            </rng:oneOrMore>
          </rng:zeroOrMore></egXML> and a reference to <ident type="class"
          >model.hiLike_sequenceOptionalRepeatable</ident> would be equivalent to: <egXML xml:lang="und"
          xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:zeroOrMore>
              <rng:ref name="hi"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="it"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="bo"/>
            </rng:zeroOrMore>
          </rng:zeroOrMore></egXML></p>
      <p>The <soCalled>sequence</soCalled> in which members of a class appear in a content model when one of the
        sequence options is used is that in which the elements are declared.</p>
      <p>In principle, all these possibilities are available to any element making reference to any class. The
          <gi>classSpec</gi> element defining the class may however limit the possibilities by means of its
          <att>generate</att> attribute, which can be used to say that this particular model may only be referenced in a
        content model with the suffixes it specifies. For example, if the <gi>classSpec</gi> for <ident type="class"
          >model.hiLike</ident> took the form <tag>classSpec ident="model.hiLike" generate="sequence
          sequenceOptional"</tag> then a content model referring to (say) <ident type="class"
          >model.hiLike_sequenceRepeatable</ident> would be regarded as invalid by an ODD processor.</p>-->
    <p>An attribute class (a <gi>classSpec</gi> of <att>type</att>
      <val>atts</val>) contains an <gi>attList</gi> element which lists the attributes that all the members of
      that class inherit from it. For example, the class <ident type='class'>att.interpLike</ident> defines a
      small set of attributes common to all elements which are members of that class: those attributes are
      listed by the <gi>attList</gi> element contained by the <gi>classSpec</gi> for <ident
      type='class'
    >att.interpLike</ident>. When processing the documentation elements for elements which are members of
      that class, an ODD processor is required to extend the <gi>attList</gi> (or equivalent) for such
      elements to include any attributes defined by the <gi>classSpec</gi> elements concerned. There is a
      single global attribute class, <ident type='class'>att.global</ident>, to which some modules contribute
      additional attributes when they are included in a schema.</p>
    <specGrp xml:id='TDSG5' n='Element specification elements'>
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/content.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/att.repeatable.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/model.contentPart.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/sequence.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/alternate.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/interleave.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/constraintDecl.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/constraint.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/constraintSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/attList.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/attDef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/attRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/datatype.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/dataRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/dataFacet.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/defaultVal.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/valDesc.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/valItem.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/valList.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/textNode.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/anyElement.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/empty.xml' />
    </specGrp>
  </div>
  <div type='div3' xml:id='TDENT'>
    <head>Macro Specifications</head>
    <p>The <gi>macroSpec</gi> element is used to declare and document predefined strings or patterns not
      otherwise documented by the elements described in this section. A corresponding <gi>macroRef</gi>
      element may be used to select a specific named pattern from those available. Patterns are used as a
      shorthand chiefly to describe common content models and datatypes, but may be used for any purpose. The
      following elements are used to represent patterns: <specList>
      <specDesc key='macroSpec' />
      <specDesc key='macroRef' atts='key' />
    </specList>
    </p>
  </div>
  <div xml:id='TDB1'>
    <head>Building a TEI Schema</head>
    <!-- this lot doesnt belong here -->
    <p>The specification elements, and some of their children, are all members of the <ident
      type='class'
    >att.identified</ident> class, from which they inherit the following attributes: <specList>
      <specDesc key='att.identified' atts='ident predeclare module' />
    </specList> This attribute class is a subclass of the <ident type='class'>att.combinable</ident> class
      from which it (and some other elements) inherits the following attribute: <specList>
      <specDesc key='att.combinable' atts='mode' />
    </specList> This attribute class, in turn, is a subclass of the <ident
      type='class'
    >att.deprecated</ident> class, from which it inherits the following attribute: <specList>
      <specDesc key='att.deprecated' atts='validUntil' />
    </specList> The <att>validUntil</att> attribute may be used to signal an intent to remove a construct
      from future versions of the schema being specified.</p>
    <xi:include href='../../Specs/att.combinable.xml' />
    <xi:include href='../../Specs/att.identified.xml' />
    <xi:include href='../../Specs/att.deprecated.xml' />
    <p>The <gi>elementSpec</gi>, <gi>attDef</gi> and <gi>schemaSpec</gi> specification elements also have an
      attribute which determines which namespace to which the object being created will belong. In the case of
        <gi>schemaSpec</gi>, this namespace is inherited by all the elements created in the schema, unless
      they have their own <att>ns</att>. <specList>
      <specDesc key='att.namespaceable' />
    </specList>
    </p>
    <xi:include href='../../Specs/att.namespaceable.xml' />
    <p>These attributes are used by an ODD processor to determine how declarations are to be combined to form
      a schema or DTD, as further discussed in this section.</p>
    <!-- end of this lot -->
    <div xml:id='TDbuild'>
      <head>TEI customizations</head>
      <p>As noted above, a TEI schema is defined by a <gi>schemaSpec</gi> element containing an arbitrary
        mixture of explicit declarations for objects (i.e. elements, classes, patterns, or macro
        specifications) and references to other objects containing such declarations (i.e. references to
        specification groups, or to modules). A major purpose of this mechanism is to simplify the process of
        defining user customizations, by providing a formal method for the user to combine new declarations
        with existing ones, or to modify particular parts of existing declarations.</p>
      <p>In the simplest case, a user-defined schema might just combine all the declarations from two
        nominated modules:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-kf' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='core' />
          <moduleRef key='linking' />
        </schemaSpec>
      </egXML>
         An ODD processor, given such a document, should combine the declarations which belong to the named
        modules, and deliver the result as a schema of the requested type. It may also generate documentation
        for the elements declared by those modules. No source is specified for the modules, and the schema
        will therefore combine the declarations found in the most recent release version of the TEI Guidelines
        known to the ODD processor in use.</p>
      <p>The value specified for the <att>source</att> attribute, when it is supplied as a URL, specifies any
        convenient location from which the relevant ODD files may be obtained. For the current release of the
        TEI Guidelines, a URL in the form
          <code>http://www.tei-c.org/Vault/P5/x.y.z/xml/tei/odd/p5subset.xml</code> may be used, where
          <code>x.y.z</code> represents the P5 version number, e.g. <code>1.3.0</code>. Alternatively, if the
        ODD files are locally installed, it may be more convenient to supply a value such as
          <val>../ODDs/p5subset.xml"</val>.
        <!--Returning to the above example, 
<egXML xml:lang="und"
       xmlns="http://www.tei-c.org/ns/Examples"><schemaSpec
                                                    ident="example" source="http://www.tei-c.org/release/xml/tei/odd/Source/Guidelines/fr/guidelines-en.xml">
<moduleRef key="core"/>
<moduleRef key="linking"/>
</schemaSpec></egXML>
would have a similar effect, except that the French language source for the
most recent version of the Guidelines would be used instead.--></p>
      <p>The value for the <att>source</att> attribute may be any form of URI. A set of TEI-conformant
        specifications in a form directly usable by an ODD processor must be available at the location
        indicated. When no <att>source</att> value is supplied, an ODD processor may either raise an error or
        assume that the location of the current release of the TEI Guidelines is intended.</p>
      <p>If the source is specified in the form of a private URI, the form recommended is
          <code>aaa:x.y.z</code>, where <code>aaa</code> is a prefix indicating the markup language in use,
        and <code>x.y.z</code> indicates the version number. For example, <code>tei:1.2.1</code> should be
        used to reference release 1.2.1 of the current TEI Guidelines. When such a URI is used, it will
        usually be necessary to translate it before such a file can be used in blind interchange.</p>
      <p>The effect of a <gi>moduleRef</gi> element is to include in the schema all declarations provided by
        that module. This may be modified by means of the attributes <att>include</att> and <att>except</att>
        which allow the encoder to supply an explicit lists of elements from the stated module which are to be
        included or excluded respectively. For example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-zo' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='core' except='add del orig reg' />
          <moduleRef key='linking' include='linkGrp link' />
        </schemaSpec>
      </egXML>
         The schema specified here will include all the elements supplied by the core module except for
          <gi>add</gi>, <gi>del</gi>, <gi>orig</gi>, and <gi>reg</gi>. It will also include only the
          <gi>linkGrp</gi> and <gi>link</gi> elements from the linking module. </p>
      <p>Alternatively, the element <gi>elementRef</gi> may be used to indicate explicitly which elements are
        to be included in a schema. The same effect as the preceding example might thus be achieved by the
        following:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-ww' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='core' except='add del orig reg' />
          <elementRef key='linkGrp' />
          <elementRef key='link' />
        </schemaSpec>
      </egXML>
         Note that in this last case, there is no need to specify the name of the module from which the two
        element declarations are to be found; in the TEI scheme, element names are unique across all modules.
        The module is simply a convenient way of grouping together a number of related declarations.</p>
      <p>In the same way, a schema may select a subset of the attributes available in a specific class, 
      using the <gi>classRef</gi> element to point to an attribute class:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-oq' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='tei' />
          <!-- ... -->
          <classRef key='att.global.linking' include='corresp' />
          <!-- ... -->
        </schemaSpec>
      </egXML>
        Here, only the <att>corresp</att> attribute is included; the other attributes in the class
        are not available. The same effect can be achieved using <att>except</att>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-om' xml:lang='en' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='tei' />
          <!-- ... -->
          <classRef key='att.global.linking' except='copyOf exclude next prev sameAs select synch' />
          <!-- ... -->
        </schemaSpec>
      </egXML>
      </p>
      <p>A schema may also include declarations for new elements, as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-ys' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='header' />
          <moduleRef key='verse' />
          <elementSpec ident='soundClip'>
            <classes>
              <memberOf key='model.pPart.data' />
            </classes>
          </elementSpec>
        </schemaSpec>
      </egXML>
         A declaration for the element <gi scheme='imaginary'>soundClip</gi>, which is not defined in the TEI
        scheme, will be added to the output schema. This element will also be added to the existing TEI class
          <ident type='class'>model.pPart.data</ident>, and will thus be available in TEI conformant
        documents. Attributes from existing TEI classes could be added to the new element using <gi>attRef</gi>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-de' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='header' />
          <moduleRef key='verse' />
          <elementSpec ident='soundClip'>
            <classes>
              <memberOf key='model.pPart.data' />
            </classes>
            <attList>
              <attRef class='att.global.source' key='source' />
            </attList>
          </elementSpec>
        </schemaSpec>
      </egXML>
        This will provide the <att>source</att> attribute from the <ident
        type='class'
      >att.global.source</ident> class on the new 
        <gi scheme='imaginary'>soundClip</gi> element.
      </p>
      <p>A schema might also include re-declarations of existing elements, as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-wi' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='header' />
          <moduleRef key='teistructure' />
          <elementSpec ident='head' mode='change'>
            <content>
              <macroRef key='macro.xtext' />
            </content>
          </elementSpec>
        </schemaSpec>
      </egXML>
         The effect of this is to redefine the content model for the element <gi>head</gi> as plain text, by
        over-riding the <gi>content</gi> child of the selected <gi>elementSpec</gi>. The attribute
        specification <code>mode="change"</code> has the effect of over-riding only those children elements of
        the <gi>elementSpec</gi> which appear both in the original specification and in the new specification
        supplied above: <gi>content</gi> in this example. Note that if the value for <att>mode</att> were
          <val>replace</val>, the effect would be to replace all children elements of the original
        specification with the children elements of the new specification, and thus (in this example) to
        delete all of them except <gi>content</gi>.</p>
      <p>A schema may not contain more than two declarations for any given component. The value of the
          <att>mode</att> attribute is used to determine exactly how the second declaration (and its
        constituents) should be combined with the first. The following table summarizes how a processor should
        resolve duplicate declarations; the term <term>identifiable</term> refers to those elements which can
        have a <att>mode</att> attribute: <table xml:id='TDbuild-table-ue'>
        <row role='label'>
          <cell>mode value</cell>
          <cell>existing declaration</cell>
          <cell>effect</cell>
        </row>
        <row>
          <cell>add</cell>
          <cell>no</cell>
          <cell>add new declaration to schema; process its children in add mode</cell>
        </row>
        <row>
          <cell>add</cell>
          <cell>yes</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>replace</cell>
          <cell>no</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>replace</cell>
          <cell>yes</cell>
          <cell>retain existing declaration; process new children in replace mode; ignore existing
              children</cell>
        </row>
        <row>
          <cell>change</cell>
          <cell>no</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>change</cell>
          <cell>yes</cell>
          <cell>process identifiable children according to their modes; process unidentifiable children in
              replace mode; retain existing children where no replacement or change is provided </cell>
        </row>
        <row>
          <cell>delete</cell>
          <cell>no</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>delete</cell>
          <cell>yes</cell>
          <cell>ignore existing declaration and its children</cell>
        </row>
      </table>
      </p>
    </div>
    <div type='div3' xml:id='ST-aliens'>
      <head>Combining TEI and Non-TEI Modules</head>
      <p>In the simplest case, all that is needed to include a non-TEI module in a schema is to reference its
        RELAX NG source using the <att>url</att> attribute on <gi>moduleRef</gi>. The following specification,
        for example, creates a schema in which declarations from the non-TEI module <ident
        type='file'
      >svg11.rng</ident> (defining Standard Vector Graphics) are included. To avoid any risk of name
        clashes, the schema specifies that all TEI patterns generated should be prefixed by the string "TEI_".
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='ST-aliens-egXML-oe' xml:lang='und' source='#UND'>
        <schemaSpec prefix='TEI_' ident='testsvg' start='TEI svg'>
          <moduleRef key='header' />
          <moduleRef key='core' />
          <moduleRef key='tei' />
          <moduleRef key='textstructure' />
          <moduleRef url='svg11.rng' />
        </schemaSpec>
      </egXML>
      </p>
      <p>This specification generates a single schema which might be used to validate either a TEI document
        (with the root element <gi>TEI</gi>), or an SVG document (with a root element <gi>svg:svg</gi>), but
        would <emph>not</emph> validate a TEI document containing <gi>svg:svg</gi> or other elements from the
        SVG language. For that to be possible, the <gi>svg:svg</gi> element must become a member of a TEI
        model class (<ptr target='#STEC' />), so that it may be referenced by other TEI elements. To achieve
        this, we modify the last <gi>moduleRef</gi> in the above example as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='ST-aliens-egXML-bm' xml:lang='und' source='#UND'>
        <moduleRef url='svg11.rng'>
          <content>
            <rng:define name='TEI_model.graphicLike' combine='choice'>
              <rng:ref name='svg' />
            </rng:define>
          </content>
        </moduleRef>
      </egXML>
      </p>
      <p>This states that when the declarations from the <ident type='file'>svg11.rng</ident> module are
        combined with those from the other modules, the declaration for the model class <ident
        type='class'
      >model.graphicLike</ident> in the TEI module should be extended to include the element
          <gi>svg:svg</gi> as an alternative. This has the effect that elements in the TEI scheme which define
        their content model in terms of that element class (notably <gi>figure</gi>) can now include it. A
        RELAX NG schema generated from such a specification can be used to validate documents in which the TEI
          <gi>figure</gi> element contains any valid SVG representation of a graphic, embedded within an
          <gi>svg:svg</gi> element.</p>
      <!-- add something on @base attribute ? -->
    </div>
    <div type='div2' xml:id='TD-LinkingSchemas'>
      <head>Linking Schemas to XML Documents</head>
      <p>Schemas can be linked to XML documents by means of the <tag type='pi'>?xml-model?</tag> processing
        instruction described in the W3C Working Group Note <title level='m'>Associating Schemas with XML
          documents</title> (<ptr target='https://www.w3.org/TR/xml-model/' />). <tag
        type='pi'
      >?xml-model?</tag> can be used for any type of schema, and may be used for multiple schemas: <eg
        xml:space='preserve'
      ><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
<?xml-model href="checkLinks.sch" type="application/xml" schematypens="http://purl.oclc.org/dsdl/schematron" ?>
<?xml-model href="tei_tite.odd" type="application/tei+xml" schematypens="http://www.tei-c.org/ns/1.0" ?>]]></eg>
        This example includes a standard RELAX NG schema, a Schematron schema which might be used for checking
        that all pointing attributes point at existing targets, and also a link to the TEI ODD file from which
        the RELAX NG schema was generated. See also <ptr target='#HDSCHSPEC' /> for details of another method
        of linking an ODD specification into your file by including a <gi>schemaSpec</gi> element in
          <gi>encodingDesc</gi>.</p>
    </div>
  </div>
  <div type='div2' xml:id='TDformal'>
    <head>Module for Documentation Elements</head>
    <p>The module described in this chapter makes available the following components:
    <moduleSpec xml:id='DTDDTD' ident='tagdocs'>
      <idno type='FPI'>Documentation Elements</idno>
      <desc xml:lang='en' versionDate='2019-07-07'>Documentation of TEI and other XML markup languages</desc>
      <desc xml:lang='fr' versionDate='2018-07-12'>Éléments de déclaration d’un modèle</desc>
      <desc xml:lang='zh-TW' versionDate='2018-07-12'>TEI模組說明</desc>
      <desc xml:lang='it' versionDate='2018-07-12'>Documentazione dei moduli TEI</desc>
      <desc xml:lang='pt' versionDate='2018-07-12'>Documentação dos módulos TEI</desc>
      <desc xml:lang='ja' versionDate='2018-07-12'>タグ定義モジュール</desc>
    </moduleSpec>
    The selection and combination of modules to form a TEI schema is
    described in <ptr target='#STIN' />.</p>
    <p>The elements described
    in this chapter are all members of one of three classes: <ident type='class'>model.oddDecl</ident>, <ident
      type='class'
    >model.oddRef</ident>, or <ident type='class'>model.phrase.xml</ident>, with the exceptions of
    <gi>schemaSpec</gi> (a member of <ident type='class'>model.divPart</ident>) and both <gi>eg</gi> and <gi>egXML</gi>
    (members of <ident type='class'>model.common</ident> and <ident
      type='class'
    >model.egLike</ident>). All of these classes are
    declared along with the other general TEI classes, in the basic
    structure module documented in <ptr target='#ST' />.</p>
    <p>In addition, some elements are members of the <ident
      type='class'
    >att.identified</ident> class, which is documented in
    <ptr target='#TDbuild' /> above.</p>
    <specGrp>
      <specGrpRef target='#TDSG1' />
      <specGrpRef target='#TDSG2' />
      <specGrpRef target='#TDSG3' />
      <specGrpRef target='#TDSG4' />
      <specGrpRef target='#TDSG5' />
    </specGrp>
  </div>
</div>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns='http://www.tei-c.org/ns/1.0'
  xmlns:rng='http://relaxng.org/ns/structure/1.0'
  xmlns:sch='http://purl.oclc.org/dsdl/schematron'
  xmlns:xi='http://www.w3.org/2001/XInclude'
  type='div1'
  xml:id='TD'
  n='27'
>
  <head>Documentation Elements</head>
  <p>This chapter describes a module which may be used for the documentation of the XML elements and element
    classes which make up any markup scheme, in particular that described by the TEI Guidelines, and also for
    the automatic generation of schemas or DTDs conforming to that documentation. It should be used also by
    those wishing to customize or modify these Guidelines in a conformant manner, as further described in
    chapters <ptr target='#MD' /> and <ptr target='#CF' /> and may also be useful in the documentation of any
    other comparable encoding scheme, even though it contains some aspects which are specific to the TEI and
    may not be generally applicable.</p>
  <p>An overview of the kind of processing environment envisaged for the module described by this chapter may
    be helpful. In the remainder of this chapter we refer to software which provides such a processing
    environment as an <term>ODD processor</term>.<note place='bottom'>ODD is short for <q>One Document Does it
        all</q>, and was the name invented by the original TEI Editors for the predecessor of the system
      currently used for this purpose. See further <ptr target='#Burnard1995b' /> and <ptr
    target='#TD-BIBL-01'
  />.</note> Like any other piece of XML software, an ODD processor may be instantiated in many ways: the
    current system uses a number of XSLT stylesheets which are freely available from the TEI, but this
    specification makes no particular assumptions about the tools which will be used to provide an ODD
    processing environment.</p>
  <p>As the name suggests, an ODD processor uses a single XML document to generate multiple outputs. These
    outputs will include: <list rend='bulleted'>
    <item>formal reference documentation for elements, attributes, element classes, patterns, etc. such as
        those provided in <ptr target='#REF-ELEMENTS' /> below;</item>
    <item>detailed descriptive documentation, embedding some parts of the formal reference documentation,
        such as the tag description lists provided in this and other chapters of these Guidelines;</item>
    <item>declarative code for one or more XML schema languages, such as RELAX NG, W3C Schema, ISO
        Schematron, or DTD.</item>
    <!-- item>declarative code for fragments which can be assembled to make up
an XML Document Type Declaration.</item-->
  </list>
  </p>
  <p>The input required to generate these outputs consists of running prose, and special purpose elements
    documenting the components (elements, classes, etc.) which are to be declared in the chosen schema
    language. All of this input is encoded in XML using elements defined in this chapter. In order to support
    more than one schema language, these elements constitute a comparatively high-level model which can then
    be mapped by an ODD processor to the specific constructs appropriate for the schema language in use.
    Although some modern schema languages such as RELAX NG or W3C Schema natively support self-documentary
    features of this kind, we have chosen to retain the ODD model, if only for reasons of compatibility with
    earlier versions of these Guidelines. For reasons of backwards compatibility, the ISO standard XML schema
    language RELAX NG (<ptr target='http://www.relaxng.org' />) may be used as a means of declaring content
    models and datatypes, but it is also possible to express content models using native TEI XML constructs.
    We also use the ISO Schematron language to define additional constraints beyond those expressed in the
    content model, as further discussed in <ptr target='#TDTAGCONS' /> below.</p>
  <p>In the TEI system, a <term>schema</term> is built by combining element and attribute declarations, more
    or less as required. Each element is documented by an appropriate <term>specification element</term> and
    has an identifier unique across the whole TEI scheme. For convenience, these specifications are grouped
    into a number of discrete <term>modules</term>, which can also be combined more or less as required. Each
    major chapter of these Guidelines defines a distinct module. Each module declares a number of
      <term>elements</term> specific to that module, and may also populate particular <term>classes</term>.
    All classes are available globally, irrespective of the module in which they are declared; particular
    modules extend the meaning of a class by adding elements or attributes to it. Wherever possible, element
    content models are defined in terms of classes rather than in terms of specific elements. Modules can also
    declare particular <term>patterns</term>, which act as short-cuts for commonly used content models or
    class references.</p>
  <p>In the present chapter, we discuss the components needed to support this system. In addition, section
      <ptr target='#TDphrase' /> discusses some general purpose elements which may be useful in any kind of
    technical documentation, wherever there is need to talk about technical features of an XML encoding such
    as element names and attributes. Section <ptr target='#TDmodules' /> discusses the elements which are used
    to document XML <term>modules</term> and their high-level components. Section <ptr target='#TDcrystals' />
    discusses the elements which document XML elements and their attributes, element classes, and generic
    patterns or macros. Finally, section <ptr target='#TDformal' /> provides a summary overview of the elements
    provided by this module.</p>
  <div type='div2' xml:id='TDphrase'>
    <head>Phrase Level Documentary Elements</head>
    <div type='div3' xml:id='TDphraseTE'>
      <head>Phrase Level Terms</head>
      <p>In any kind of technical documentation, the following phrase-level elements may be found useful for
        marking up strings of text which need to be distinguished from the running text because they come from
        some formal language: <specList>
        <specDesc key='code' atts='lang' />
        <specDesc key='ident' />
      </specList> Like other phrase-level elements used to indicate the semantics of a typographically
        distinct string, these are members of the <ident type='class'>model.emphLike</ident> class. They are
        available anywhere that running prose is permitted when the module defined by this chapter is included
        in a schema.</p>
      <p>The <gi>code</gi> and <gi>ident</gi> elements are intended for use when citing brief passages in some
        formal language such as a programming language, as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDphraseTE-egXML-mq' source='#UND'>
        <p>If the variable <ident>z</ident> has a value of zero, a statement such as <code>x=y/z</code> will
            usually cause a fatal error.</p>
      </egXML>
      </p>
      <p>If the cited phrase is a mathematical or chemical formula, the more specific <gi>formula</gi> element
        defined by the <ident type='module'>figures</ident> module (<ptr target='#FTFOR' />) may be more
        appropriate.</p>
      <p>A further group of similar phrase-level elements is also defined for the special case of representing
        parts of an XML document: <specList>
        <specDesc key='att' />
        <specDesc key='gi' />
        <specDesc key='tag' />
        <specDesc key='val' />
      </specList> These elements constitute the <ident type='class'>model.phrase.xml</ident> class, which is
        also a subclass of <ident type='class'>model.phrase</ident>. They are also available anywhere that
        running prose is permitted when the module defined by this chapter is included in a schema.</p>
      <p>As an example of the recommended use of these elements, we quote from an imaginary TEI working paper:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDphraseTE-egXML-ak' source='#NONE'>
        <p>The <gi>gi</gi> element is used to tag element
            names when they appear in the text; the <gi>tag</gi> element however is used to show how a tag as
            such might appear. So one might talk of an occurrence of the <gi>blort</gi> element which had been
            tagged <tag>blort type='runcible'</tag>. The <att>type</att> attribute may take any name token as
            value; the default value is <val>spqr</val>, in memory of its creator.</p>
      </egXML>
      </p>
      <p>Within technical documentation, it is also often necessary to provide more extended examples of usage
        or to present passages of markup for discussion. The following special elements are provided for these
        purposes: <specList>
        <specDesc key='eg' />
        <specDesc key='egXML' />
      </specList>
      </p>
      <p>Like the <gi>code</gi> element, the <gi>egXML</gi> element is used to mark strings of formal code, or
        passages of XML markup. The <gi>eg</gi> element may be used to enclose any kind of example, which will
        typically be rendered as a distinct block, possibly using particular formatting conventions, when the
        document is processed. It is a specialized form of the more general <gi>q</gi> element provided by the
        TEI core module. In documents containing examples of XML markup, the <gi>egXML</gi> element should be
        used for preference, as further discussed below in <ptr target='#TDeg' />, since the content of this
        element can be checked for well-formedness.</p>
      <p>These elements are added to the class <ident type='class'>model.egLike</ident> when this module is
        included in a schema. That class is a part of the general <ident type='class'>model.inter</ident>
        class, thus permitting <gi>eg</gi> or <gi>egXML</gi> elements to appear either within or between
        paragraph-like elements.</p>
    </div>
    <div type='div3' xml:id='TDphraseEA'>
      <head>Element and Attribute Descriptions</head>
      <p>Within the body of a document using this module, the following elements may be used to reference
        parts of the specification elements discussed in section <ptr target='#TDcrystals' />, in particular
        the brief prose descriptions these provide for elements and attributes. <specList>
        <specDesc key='specList' />
        <specDesc key='specDesc' atts='atts' />
      </specList>
      </p>
      <p>TEI practice recommends that a <gi>specList</gi> listing the elements under discussion introduce each
        subsection of a module's documentation. The source for the present section, for example, begins as
        follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDphraseEA-egXML-jl' source='#SELF'>
        <div>
          <head>Element and Attribute Descriptions</head>
          <p
          >Within the body of a document using this module, the following elements may be used to reference parts of the specification elements
discussed in section <ptr
            target='#TDcrystals'
          />, in particular the brief prose descriptions these provide for elements and attributes.
              <specList>
            <specDesc key='specList' />
            <specDesc key='specDesc' atts='atts' />
          </specList></p>
          <p>TEI practice recommends that a <gi>specList</gi> listing the elements under … </p>
          <!-- ... -->
        </div>
      </egXML>
      </p>
      <p>When formatting the <gi>ptr</gi> element in this example, an ODD processor might simply generate the
        section number and title of the section referred to, perhaps additionally inserting a link to the
        section. In a similar way, when processing the <gi>specDesc</gi> elements, an ODD processor may
        recover relevant details of the elements being specified (<gi>specList</gi> and <gi>specDesc</gi> in
        this case) from their associated declaration elements: typically, the details recovered will include a
        brief description of the element and its attributes. These, and other data, will be stored in a
        specification element elsewhere within the current document, or they may be supplied by the ODD
        processor in some other way, for example from a database. For this reason, the link to the required
        specification element is always made using a TEI-defined key rather than an XML IDREF value. The ODD
        processor uses this key as a means of accessing the specification element required. There is no
        requirement that this be performed using the XML ID/IDREF mechanism, but there is an assumption that
        the identifier be unique.</p>
      <p>A <gi>specDesc</gi> generates in the documentation the identifier, and also the contents of the
          <gi>desc</gi> child of whatever specification element is indicated by its <att>key</att> attribute,
        as in the example above. Documentation for any attributes specified by the <att>atts</att> attribute
        will also be generated as an associated attribute list.</p>
      <specGrp xml:id='TDSG1' n='Phrase-level elements for tag documentation'>
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/att.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/code.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/eg.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/egXML.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/gi.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/ident.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/tag.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/val.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specList.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specDesc.xml' />
      </specGrp>
    </div>
  </div>
  <div type='div2' xml:id='TDmodules'>
    <head>Modules and Schemas</head>
    <p>As mentioned above, the primary purpose of this module is to facilitate the documentation and creation
      of an XML schema derived from the TEI Guidelines. The following elements are provided for this purpose: <specList>
      <specDesc key='schemaSpec' />
      <specDesc key='moduleSpec' />
      <specDesc key='moduleRef' atts='include except' />
      <specDesc key='specGrp' />
      <specDesc key='specGrpRef' />
      <specDesc key='attRef' />
      <specDesc key='elementRef' />
    </specList>
      <!-- HIC DESUNT MULTA --> A <term>module</term> is a convenient way of grouping together element and
      other declarations, and of associating an externally-visible name with the resulting group. A
        <term>specification group</term> performs essentially the same function, but the resulting group is
      not accessible outside the scope of the ODD document in which it is defined, whereas a module can be
      accessed by name from any TEI schema specification. Elements, and their attributes, element classes, and
      patterns are all individually documented using further elements described in section <ptr
      target='#TDcrystals'
    /> below; part of that specification includes the name of the module to which the
      component belongs.</p>
    <p>An ODD processor generating XML DTD or schema fragments from a document marked up according to the
      recommendations of this chapter will generate such fragments for each <gi>moduleSpec</gi> element found.
      For example, the chapter documenting the TEI module for names and dates contains a module specification
      like the following:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDmodules-egXML-au' source='#SELF'>
      <moduleSpec ident='namesdates'>
        <idno type='FPI'>Names and Dates</idno>
        <desc>Additional elements for names and dates</desc>
      </moduleSpec>
    </egXML>
       together with specifications for all the elements, classes, and patterns which make up that module,
      expressed using <gi>elementSpec</gi>, <gi>classSpec</gi>, or <gi>macroSpec</gi> elements as appropriate.
      (These elements are discussed in section <ptr target='#TDcrystals' /> below.) Each of those
      specifications carries a <att>module</att> attribute, the value of which is <code>namesdates</code>. An
      ODD processor encountering the <gi>moduleSpec</gi> element above can thus generate a schema fragment for
      the TEI <ident type='module'>namesdates</ident> module that includes declarations for all the elements
      (etc.) which reference it.</p>
    <p>In most realistic applications, it will be desirable to combine more than one module together to form a
      complete <term>schema</term>. A schema consists of references to one or more modules or specification
      groups, and may also contain explicit declarations or redeclarations of elements (see further <ptr
      target='#TDbuild'
    />). Any combination of modules can be used to create a schema <note
      place='bottom'
    >The distinction between base and additional tagsets in earlier versions of the TEI scheme has not
        been carried forward into P5.</note>
    </p>
    <p>A schema can combine references to TEI modules with references to other (non-TEI) modules using
      different namespaces, for example to include mathematical markup expressed using MathML in a TEI
      document. By default, the effect of combining modules is to allow all of the components declared by the
      constituent modules to coexist (where this is syntactically possible: where it is not—for example,
      because of name clashes—a schema cannot be generated). It is also possible to over-ride declarations
      contained by a module, as further discussed in section <ptr target='#TDbuild' /></p>
    <p>It is often convenient to describe and operate on sets of declarations smaller than the whole, and to
      document them in a specific order: such collections are called <term>specGrps</term> (specification
      groups). Individual <gi>specGrp</gi> elements are identified using the global <att>xml:id</att>
      attribute, and may then be referenced from any point in an ODD document using the <gi>specGrpRef</gi>
      element. This is useful if, for example, it is desired to describe particular groups of elements in a
      specific sequence. Note however that the order in which element declarations appear within the schema
      code generated from an ODD file element is not in general affected by the order of declarations within a
        <gi>specGrp</gi>.</p>
    <p>An ODD processor will generate a piece of schema code corresponding with the declarations contained by
      a <gi>specGrp</gi> element in the documentation being output, and a cross-reference to such a piece of
      schema code when processing a <gi>specGrpRef</gi>. For example, if the input text reads
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDmodules-egXML-yd' source='#NONE'>
      <p>This module contains three red elements: <specGrp xml:id='RED'>
        <elementSpec ident='beetroot'>
          <!-- ... -->
        </elementSpec>
        <elementSpec ident='east'>
          <!-- ... -->
        </elementSpec>
        <elementSpec ident='rose'>
          <!-- ... -->
        </elementSpec>
      </specGrp> and two blue ones: <specGrp xml:id='BLUE'>
        <elementSpec ident='sky'>
          <!-- ... -->
        </elementSpec>
        <elementSpec ident='bayou'>
          <!-- ... -->
        </elementSpec>
      </specGrp></p>
    </egXML>
       then the output documentation will replace the two <gi>specGrp</gi> elements above with a
      representation of the schema code declaring the elements <gi scheme='imaginary'>beetroot</gi>, <gi
      scheme='imaginary'
    >east</gi>, and <gi scheme='imaginary'>rose</gi> and that declaring the elements <gi
      scheme='imaginary'
    >sky</gi> and <gi scheme='imaginary'>bayou</gi> respectively. Similarly, if the
      input text contains elsewhere a passage such as
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDmodules-egXML-oo' source='#NONE'>
      <div>
        <head>An overview of the imaginary module</head>
        <p>The imaginary module contains declarations for coloured things: <specGrpRef target='#RED' />
            <specGrpRef target='#BLUE' />
          </p>
      </div>
    </egXML>
       then the <gi>specGrpRef</gi> elements may be replaced by an appropriate piece of reference text such as
        <q>The RED elements were declared in section 4.2 above</q>, or even by a copy of the relevant
      declarations. As stated above, the order of declarations within the imaginary module described above
      will not be affected in any way. Indeed, it is possible that the imaginary module will contain
      declarations not present in any specification group, or that the specification groups will refer to
      elements that come from different modules. Specification groups are always local to the document in
      which they are defined, and cannot be referenced externally (unlike modules).</p>
    <specGrp xml:id='TDSG2' n='Modules and Specification Groups'>
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/classRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/elementRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/macroRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/moduleRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/moduleSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/schemaSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specGrp.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/specGrpRef.xml' />
      <!--&stringVal;-->
    </specGrp>
  </div>
  <div type='div2' xml:id='TDcrystals'>
    <head>Specification Elements</head>
    <p>The following elements are used to specify elements, classes, patterns, and datatypes: <specList>
      <specDesc key='elementSpec' />
      <specDesc key='classSpec' atts='generate' />
      <specDesc key='macroSpec' />
      <specDesc key='dataSpec' />
    </specList>
    </p>
    <p>Unlike most elements in the TEI scheme, each of these <soCalled>specification elements</soCalled> has a
      fairly rigid internal structure consisting of a large number of child elements which are always
      presented in the same
      order.
      Furthermore, since these elements all describe markup objects in broadly similar ways, they have several
      child elements in common. In the remainder of this chapter, we discuss first the elements which are
      common to all the specification elements, and then those which are specific to a particular type.</p>
    <p>Specification elements may appear at any point in an ODD document, both between and within paragraphs
      as well as inside a <gi>specGrp</gi> element, but the specification element for any particular component
      may only appear once (except in the case where a modification is being defined; see further <ptr
      target='#TDbuild'
    />). The order in which they appear will not affect the order in which they are
      presented within any schema module generated from the document. In documentation mode, however, an ODD
      processor will output the schema declarations corresponding with a specification element at the point in
      the text where they are encountered, provided that they are contained by a <gi>specGrp</gi> element,
      <!--. It will usually be convenient to group such declarations
together in some kind of logical sequence using the <gi>specGrp</gi>
element -->
      as discussed in the previous section. An ODD processor will also associate all declarations found with
      the nominated module, thus including them within the schema code generated for that module, and it will
      also generate a full reference description for the object concerned in a catalogue of markup objects.
      These latter two actions always occur irrespective of whether or not the declaration is included in a
        <gi>specGrp</gi>.</p>
    <specGrp xml:id='TDSG3' n='Specification elements'>
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/elementSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/classSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/dataSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/macroSpec.xml' />
    </specGrp>
  </div>
  <div type='div3' xml:id='TDcrystalsCE'>
    <head>Common Elements</head>
    <p>This section discusses the child elements common to all of the specification elements; some of these
      are defined in the core module (<ptr target='#COHTG' />). These child elements are used to specify the
      naming, description, exemplification, and classification of the specification elements.</p>
    <div type='div4' xml:id='TDcrystalsCEdc'>
      <head>Description of Components</head>
      <p>
        <specList>
          <specDesc key='gloss' />
          <specDesc key='desc' />
          <specDesc key='equiv' atts='uri filter name predicate' />
          <specDesc key='altIdent' />
          <specDesc key='listRef' />
          <specDesc key='remarks' />
        </specList>
      </p>
      <p>The <gi>gloss</gi> element may be used to provide a brief explanation for the name of the object if
        this is not self-explanatory. For example, the specification for the element <gi>ab</gi> used to mark
        arbitrary blocks of text begins as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-gu'>
        <elementSpec module='linking' ident='ab'>
          <gloss>anonymous block</gloss>
          <!--... -->
        </elementSpec>
      </egXML>
         A <gi>gloss</gi> may also be supplied for an attribute name or an attribute value in similar
        circumstances:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-vf'>
        <valList type='open'>
          <valItem ident='susp'>
            <gloss>suspension</gloss>
            <desc>the abbreviation provides the first letter(s) of the word or phrase, omitting the
                remainder.</desc>
          </valItem>
          <valItem ident='contr'>
            <gloss>contraction</gloss>
            <desc>the abbreviation omits some letter(s) in the middle.</desc>
          </valItem>
          <!--...-->
        </valList>
      </egXML>
      </p>
      <p>Note that the <gi>gloss</gi> element is needed to explain the significance of the identifier for an
        item only when this is not apparent, for example because it is abbreviated, as in the above example.
        It should not be used to provide a full description of the intended meaning (this is the function of
        the <gi>desc</gi> element), nor to comment on equivalent values in other schemes (this is the purpose
        of the <gi>equiv</gi> element), nor to provide alternative versions of the <att>ident</att> attribute
        value in other languages (this is the purpose of the <gi>altIdent</gi> element).</p>
      <p>The contents of the <gi>desc</gi> element provide a brief characterization of the intended function
        of the object being documented in a form that permits its quotation out of context, as in the
        following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-ly'>
        <elementSpec module='core' ident='foreign'>
          <!--... -->
          <desc xml:lang='en' versionDate='2007-07-21'>identifies a word or phrase as belonging to some
              language other than that of the surrounding text. </desc>
          <!--... -->
        </elementSpec>
      </egXML>
         By convention, a <gi>desc</gi> element begins with a verb such as <mentioned>contains</mentioned>,
          <mentioned>indicates</mentioned>, <mentioned>specifies</mentioned>, etc. and contains a single
        clause.</p>
      <p>Both the <gi>gloss</gi> and <gi>desc</gi> elements (in
        addition to <gi>exemplum</gi>, <gi>remarks</gi>, and
        <gi>valDesc</gi>) are members of <ident type='class'>att.translatable</ident>, and thus carry the
        <att>versionDate</att> attributre. Where specifications are
        supplied in multiple languages, these elements may be repeated
        as often as needed. Each such element should carry both an
        <att>xml:lang</att> and a <att>versionDate</att> attribute to
        indicate the language used and the date on which the
        translated text was last checked against its source.</p>
      <xi:include href='../../Specs/att.translatable.xml' />
      <p>The <gi>equiv</gi> element is used to document equivalencies between the concept represented by this
        object and the same concept as described in other schemes or ontologies. The <att>uri</att> attribute
        is used to supply a pointer to some location where such external concepts are defined. For example, to
        indicate that the TEI <gi>death</gi> element corresponds to the concept defined by the CIDOC CRM
        category E69, the declaration for the former might begin as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-jz' source='#UND'>
        <elementSpec module='namesdates' ident='death'>
          <equiv name='E69' uri='http://cidoc.ics.forth.gr/' />
          <desc>
            <!--... -->
          </desc>
        </elementSpec>
      </egXML>
      </p>
      <p>The <gi>equiv</gi> element may also be used to map newly-defined elements onto existing constructs in
        the TEI, using the <att>filter</att> and <att>name</att> attributes to point to an implementation of
        the mapping. This is useful when a TEI customization (see <ptr target='#MD' />) defines
          <soCalled>shortcuts</soCalled> for convenience of data entry or markup readability. For example,
        suppose that in some TEI customization an element <gi scheme='imaginary'>bo</gi> has been defined
        which is conceptually equivalent to the standard markup construct <tag>hi rend='bold'</tag>. The
        following declarations would additionally indicate that instances of the <gi
        scheme='imaginary'
      >bo</gi> element can be converted to canonical TEI by obtaining a filter from the URI specified, and
        running the procedure with the name <ident>bold</ident>. The <att>mimeType</att> attribute specifies
        the language (in this case XSL) in which the filter is written:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-mf'>
        <elementSpec ident='bo' ns='http://www.example.com/ns/nonTEI'>
          <equiv filter='http://www.example.com/equiv-filter.xsl' mimeType='text/xsl' name='bold' />
          <gloss>bold</gloss>
          <desc>contains a sequence of characters rendered in a bold face.</desc>
          <!-- ... -->
        </elementSpec>
      </egXML>
      </p>
      <p>The <gi>altIdent</gi> element is used to provide an alternative name for an object, for example using
        a different natural language. Thus, the following might be used to indicate that the <gi>abbr</gi>
        element should be identified using the German word <foreign>Abkürzung</foreign>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-aq' xml:lang='de'>
        <elementSpec ident='abbr' mode='change'>
          <altIdent xml:lang='de'>Abkürzung</altIdent>
          <!--...-->
        </elementSpec>
      </egXML>
         In the same way, the following specification for the <gi>graphic</gi> element indicates that the
        attribute <att>url</att> may also be referred to using the alternate identifier <ident>href</ident>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-ic' xml:lang='und'>
        <elementSpec ident='graphic' mode='change'>
          <attList>
            <attDef mode='change' ident='url'>
              <altIdent>href</altIdent>
            </attDef>
            <!-- ... -->
          </attList>
        </elementSpec>
      </egXML>
      </p>
      <p>By default, the <gi>altIdent</gi> of a component is identical to the value of its <att>ident</att>
        attribute.</p>
      <p>The <gi>remarks</gi> element contains any additional commentary about how the item concerned may be
        used, details of implementation-related issues, suggestions for other ways of treating related
        information etc., as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-su'>
        <elementSpec module='core' ident='foreign'>
          <!--... -->
          <remarks>
            <p>This element is intended for use only where no other element is available to mark the phrase
                or words concerned. The global <att>xml:lang</att> attribute should be used in preference to
                this element where it is intended to mark the language of the whole of some text element.</p>
            <p>The <gi>distinct</gi> element may be used to identify phrases belonging to sublanguages or
                registers not generally regarded as true languages.</p>
          </remarks>
          <!--... -->
        </elementSpec>
      </egXML>
      </p>
      <p> A specification element will usually conclude with a list of references, each tagged using the
        standard <gi>ptr</gi> element, and grouped together into a <gi>listRef</gi> element: in the case of
        the <gi>foreign</gi> element discussed above, the list is as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEdc-egXML-wm' xml:lang='und' source='#UND'>
        <listRef>
          <ptr target='#COHQHF' />
        </listRef>
      </egXML>
         where the value <val>COHQF</val> is the identifier of the section in these Guidelines where this
        element is fully documented.</p>
    </div>
    <div type='div4' xml:id='TDeg'>
      <head>Exemplification of Components</head>
      <p>
        <specList>
          <specDesc key='exemplum' />
          <specDesc key='eg' />
          <specDesc key='egXML' atts='valid source' />
        </specList>
      </p>
      <p>The <gi>exemplum</gi> element is used to combine a single illustrative example with an optional
        paragraph of commentary following or preceding it. The illustrative example itself may be marked up
        using either the <gi>eg</gi> or the <gi>egXML</gi> element.</p>
      <p>The <att>source</att> attribute may be used on either element to indicate the source from which an
        example is taken, typically by means of a pointer to an entry in an associated bibliography, as in the
        following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDeg-egXML-bv' xml:lang='fr'>
  &lt;exemplum versionDate="2008-04-06" xml:lang="fr"&gt;
  &lt;p&gt;L'element &lt;gi&gt;foreign&lt;/gi&gt; s'applique également aux termes considerés étrangers.&lt;/p&gt;
    &lt;egXML xmlns="http://www.tei-c.org/ns/Examples" source="#fr-ex-Queneau_Journ"&gt;
      &lt;p&gt;Pendant ce temps-là, dans le bureau du rez- de-chaussée, les secrétaires faisaient du
        &lt;foreign xml:lang="en"&gt;hulla-hoop&lt;/foreign&gt;.&lt;/p&gt;
    &lt;/egXML&gt;
  &lt;/exemplum&gt;
</egXML>
      </p>
      <p>When, as here, an example contains valid XML markup, the <gi>egXML</gi> element should be used. In
        such a case, it will clearly be necessary to distinguish the markup within the example from the markup
        of the document itself. In an XML environment, this is easily done by using a different name space for
        the content of the <gi>egXML</gi> element. For example:
        <eg
        xml:space='preserve'
      ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This <term>recursion</term> is 
  giving me a headache.</egXML></p>]]></eg></p>
      <p>Alternatively, the XML tagging within an example may be <soCalled>escaped</soCalled>, either by using
        entity references to represent the opening angle bracket, or by wrapping the whole example in a CDATA
        marked section: <eg
        xml:space='preserve'
      ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples">
  This &lt;term&gt;recursion&lt;/term&gt; is 
  giving me a headache.</egXML></p>]]></eg> or, equivalently:
        <eg
        xml:space='preserve'
      ><![CDATA[<p>The <gi>term</gi> element may be used 
to mark any technical term, thus:
<egXML xmlns="http://www.tei-c.org/ns/Examples"><![CDATA[
  This <term>recursion</term> is 
  giving me a headache.]]]]><![CDATA[></egXML></p>]]></eg>
        However, escaping the markup in this way will make it impossible to validate, and should therefore
        generally be avoided.</p>
      <p>If the XML contained in an example is not well-formed then it must either be enclosed in a CDATA
        marked section, or <soCalled>escaped</soCalled> as above: this applies whether the <gi>eg</gi> or
          <gi>egXML</gi> is used. The <att>valid</att> attribute on <gi>egXML</gi> may be used to indicate the
        XML validity of the example with respect to some schema, as being valid, invalid, or feasibly valid.</p>
      <p>The <gi>egXML</gi> element should not be used to tag non-XML examples: the general purpose
          <gi>eg</gi> or <gi>q</gi> elements should be used for such purposes.</p>
    </div>
    <div type='div4' xml:id='TDcrystalsCEcl'>
      <head>Classification of Components</head>
      <p>In the TEI scheme elements are assigned to one or more <term>classes</term>, which may themselves
        have subclasses. The following elements are used to indicate class membership: <specList>
        <specDesc key='classes' />
        <specDesc key='memberOf' atts='key' />
      </specList>
      </p>
      <p>The <gi>classes</gi> element appears within either the <gi>elementSpec</gi> or <gi>classSpec</gi>
        element. It specifies the classes of which the element or class concerned is a member by means of one
        or more <gi>memberOf</gi> child elements. Each such element references a class by means of its
          <att>key</att> attribute. Classes themselves are defined by the <gi>classSpec</gi> element described
        in section <ptr target='#TDCLA' /> below.</p>
      <p>For example, to show that the element <gi>gi</gi> is a member of the class <ident
        type='class'
      >model.phrase.xml</ident>, the <gi>elementSpec</gi> which documents this element contains the
        following <gi>classes</gi> element:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDcrystalsCEcl-egXML-tu' xml:lang='und' source='#UND'>
        <classes>
          <memberOf key='model.phrase.xml' />
        </classes>
      </egXML>
      </p>
      <specGrp xml:id='TDSG4' n='Common specification elements'>
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/remarks.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/listRef.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/exemplum.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/classes.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/memberOf.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/equiv.xml' />
        <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/altIdent.xml' />
      </specGrp>
    </div>
  </div>
  <div type='div3' xml:id='TDTAG'>
    <head>Element Specifications</head>
    <p>The <gi>elementSpec</gi> element is used to document an element
    type, together with its associated attributes. In addition to the
    elements listed above, it may contain the following subcomponents:
    <specList>
      <specDesc key='content' atts='autoPrefix' />
      <specDesc key='constraintSpec' atts='scheme' />
      <specDesc key='attList' atts='org' />
      <specDesc key='model' atts='behaviour' />
    </specList>
    </p>
    <p>These subcomponents are discussed in the following sections.</p>
    <div xml:id='DEFCON'>
      <head>Defining Content Models</head>
      <p>As described in <ptr target='#SG132' /> and <ptr target='#SG143' />, the <term
      >content</term> of the element being
      defined — that is, what elements are allowed inside it, and in
      what order they are permitted — is described by its
      <term>content model</term>. The content model is defined by the
      <gi>content</gi> child of <gi>elementSpec</gi>. There are three
      distinctly different ways of specifying a content model:
      <list rend='bulleted'>
        <item>The content model can be described using TEI elements
        defined by this chapter, as discussed in <ptr target='#DEFCONTEI' /> immediately below. Two such TEI elements
        that may be used to define a content model are
        <gi>dataRef</gi> and <gi>valList</gi>. But because these are
        most often used to define attribute values, they are discussed
        separately near the beginning and towards the end of <ptr target='#TDATTvs' />, respectively.</item>
        <item>Alternatively, and primarily for backwards
        compatibility, the content model may be expressed using a
        RELAX NG pattern. This is discussed in <ptr target='#TDTAGCONT' />, below.</item>
        <item>Lastly, content models may be expressed using a schema
        language other than TEI or RELAX NG, but no further
        recommendations on doing so are provided by these
        Guidelines.</item>
      </list></p>
      <div xml:id='DEFCONTEI'>
        <head>Defining Content Models: TEI</head>
        <p>In the simplest case, the content model of an element may
        be expressed using a single <gi>empty</gi> element as the only
        child of <gi>content</gi>. This describes the element being
        defined as <term>empty</term>, meaning a valid instance of
        said element can not have any content.<note place='bottom'>It
        would still be allowed to contain comments or processing
        instructions, as these are not considered part of the content
        model.</note>
        <specList>
          <specDesc key='empty' />
        </specList>
      </p>
        <p>More commonly, one or more of the following elements are used
      to define a content model:
      <specList>
          <specDesc key='elementRef' />
          <specDesc key='anyElement' />
          <specDesc key='classRef' />
          <specDesc key='macroRef' />
        </specList>
      </p>
        <p>An <gi>elementRef</gi> provides the name of an element which
      may appear at a certain point in a content model. An
      <gi>anyElement</gi> also asserts that an element may appear at a
      certain point in a content model, but rather than providing the
      name of a particular element type that may appear, any element
      regardless of its name may appear (and may have any attributes).
      A <gi>classRef</gi> provides the name of a model class, members
      of which may appear at a certain point in content model.<note place='bottom'>The <gi
        >classRef</gi> element may be used to
      refer to attribute classes, but this should not be done within a
      <gi>content</gi>.</note> A <gi>macroRef</gi> provides the name
      of a predefined macro, the expansion of which is to be inserted
      at a certain point in a content model.</p>
        <p>These three elements are all members of an attribute class
      which provides attributes that further modify their significance
      as follows:
      <specList>
          <specDesc key='att.repeatable' atts='minOccurs maxOccurs' />
        </specList>
      </p>
        <p>Additionally, three wrapper elements are provided to indicate
      whether the components listed as their children form a sequence,
      an alternation, or are interleaved:
      <specList>
          <specDesc key='sequence' />
          <specDesc key='alternate' />
          <specDesc key='interleave' />
        </specList>
      Note, however, that current ODD processing software will
      not be able to convert a content model that uses <gi>interleave</gi>
      to a DTD. These <title>Guidelines</title> recommend against
      using <gi>interleave</gi> when generating XSD schemas, as not
      all cases of interleave can be expressed in XSD (especially
      those that are likely to be the most useful).</p>
        <p>These three wrapper elements are also members of <ident
          type='class'
        >att.repeatable</ident>. References listed as
      children of <gi>sequence</gi> must appear in the order and
      cardinality specified whereas references listed as children
      of <gi>interleave</gi> may appear in any order. Only one of the 
      references listed as children of <gi>alternate</gi> may appear, although the
      cardinality of the <gi>alternate</gi> itself applies. Thus the
      following fanciful content model permits either any number of
      <gi>ptr</gi> elements (except zero) or any number of
      <gi>ref</gi> elements (except zero); at least one element must
      be present, but having both a <gi>ptr</gi> and a <gi>ref</gi> would be
      invalid.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='DEFCONTEI-egXML-hd' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <elementRef key='ptr' minOccurs='1' maxOccurs='unbounded' />
              <elementRef key='ref' minOccurs='1' maxOccurs='unbounded' />
            </alternate>
          </content>
        </egXML>
      However, the following content model permits any number of
      either <gi>ptr</gi> or <gi>ref</gi> elements (except zero); one
      element must be present, and having both <gi>ptr</gi> elements
      and <gi>ref</gi> elements (even intermixed) would be valid.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='DEFCONTEI-egXML-em' xml:lang='und' source='#NONE'>
          <content>
            <alternate minOccurs='1' maxOccurs='unbounded'>
              <elementRef key='ptr' />
              <elementRef key='ref' />
            </alternate>
          </content>
        </egXML>
      </p>
        <p>The <gi>sequence</gi>, <gi>alternate</gi>, and <gi>interleave</gi>
      elements may be used in combination with great expressive power. For example, in
      the following example, which might be imagined as a clean
      replacement for the content of the <gi>choice</gi> element, one
      and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or
      <gi>abbr</gi> and <gi>expan</gi> is allowed, in each case only
      in the order specified.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <sequence>
                <elementRef key='sic' />
                <elementRef key='corr' />
              </sequence>
              <sequence>
                <elementRef key='orig' />
                <elementRef key='reg' />
              </sequence>
              <sequence>
                <elementRef key='abbr' />
                <elementRef key='expan' />
              </sequence>
            </alternate>
          </content>
        </egXML>
      In the above example, the alternation of element pairs must be
      encoded in the order specified (for example, <gi>sic</gi> and then
      <gi>corr</gi>). In the next example, which also might be
      imagined as a clean replacement for the content of the
      <gi>choice</gi> element, this restriction is removed. That is,
      one and only one of the element pairs <gi>sic</gi> and
      <gi>corr</gi>, <gi>orig</gi> and <gi>reg</gi>, or <gi>abbr</gi>
      and <gi>expan</gi> is allowed, but in each case the members
      of the pair may occur in either order.
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <interleave>
                <elementRef key='sic' />
                <elementRef key='corr' />
              </interleave>
              <interleave>
                <elementRef key='orig' />
                <elementRef key='reg' />
              </interleave>
              <interleave>
                <elementRef key='abbr' />
                <elementRef key='expan' />
              </interleave>
            </alternate>
          </content>
        </egXML>
      </p>
        <p>This next example, which might be imagined as a
      clean replacement for the content of the <gi>person</gi>
      element, declares that the element must contain one
      <gi>persName</gi> element, either both <gi>birth</gi> and
      <gi>death</gi> elements (in that order) or a single
      <gi>floruit</gi> element, and one <gi>note</gi> element in any
      order:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:lang='und' source='#NONE'>
          <content>
            <interleave>
              <elementRef key='persName' />
              <alternate minOccurs='0' maxOccurs='1'>
                <sequence>
                  <elementRef key='birth' />
                  <elementRef key='death' />
                </sequence>
                <elementRef key='floruit' />
              </alternate>
              <elementRef key='note' />
            </interleave>
          </content>
        </egXML>
      In the following example, which might be imagined as a clean
      replacement for the content of the <gi>address</gi> element, the
      encoder is given a choice of either:
      <list>
          <item>a single <gi>street</gi> followed by a single
        <gi>placeName</gi> followed by a single <gi>postCode</gi>
        followed by an optional <gi>country</gi>, or</item>
          <item>2, 3, or 4
        <gi>addrLine</gi> elements.</item>
        </list>
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='DEFCONTEI-egXML-lm' xml:lang='und' source='#NONE'>
          <content>
            <alternate>
              <sequence>
                <elementRef key='street' />
                <elementRef key='placeName' />
                <elementRef key='postCode' />
                <elementRef key='country' minOccurs='0' maxOccurs='1' />
              </sequence>
              <elementRef key='addrLine' minOccurs='2' maxOccurs='4' />
            </alternate>
          </content>
        </egXML>
      </p>
        <p>In addition to expressing where certain elements, members of
      a class of elements, or constructs matching a predefined macro
      may occur inside an element, a content model may permit a string
      of zero or more Unicode characters to occur at a certain point
      in the content model. This is indicated by supplying the element
      <gi>textNode</gi> within the <gi>content</gi> element.
      <specList>
          <specDesc key='textNode' />
        </specList>
      If nothing but a <gi>textNode</gi> element is present inside a
      <gi>content</gi> element, valid instances of the element being
      defined may contain a sequence of zero or more Unicode
      characters, but may not contain any elements.<note place='bottom'>This content model is not used very often in the
      TEI scheme. Because only Unicode characters are permitted, there
      is no way to record characters that are not (yet) represented in
      Unicode. Thus in TEI instead of <gi>textNode</gi> we often use a
      reference to <ident type='macro'>macro.xtext</ident> which
      permits both Unicode characters and the <gi>g</gi>
      element.</note></p>
      </div>
      <div xml:id='TDTAGCONT'>
        <head>Defining Content Models: RELAX NG</head>
        <p>Element content models may also be defined using RELAX NG
      patterns. Here is a very simple example
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONT-egXML-sj' xml:lang='und' source='#UND'>
          <content>
            <rng:text />
          </content>
        </egXML>
      The element within whose specification element this
      <gi>content</gi> element appears will have a content model which
      is expressed in RELAX NG as <code>text</code>, using the RELAX
      NG namespace. This model will be copied unchanged to the output
      when RELAX NG schemas are being generated. When an XML DTD is
      being generated, an equivalent declaration (in this case
      <code>(#PCDATA)</code>) will be output.</p>
        <p>Here is a more complex example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONT-egXML-qx' xml:lang='und' source='#UND'>
          <content>
            <rng:group>
              <rng:ref name='fileDesc' />
              <rng:zeroOrMore>
                <rng:ref name='model.teiHeaderPart' />
              </rng:zeroOrMore>
              <rng:optional>
                <rng:ref name='revisionDesc' />
              </rng:optional>
            </rng:group>
          </content>
        </egXML>
         This is the content model for the <gi>teiHeader</gi> element, expressed in the RELAX NG syntax, which
        again is copied unchanged to the output during schema generation. The equivalent DTD notation
        generated from this is <code>(fileDesc, (%model.teiHeaderPart;)*, revisionDesc?)</code>.</p>
        <p>The RELAX NG language does not formally distinguish element names, attribute names, class names, or
        macro names: all names are patterns which are handled in the same way, as the above example shows.
        Within the TEI scheme, however, different naming conventions are used to distinguish amongst the
        objects being named. Unqualified names (<code>fileDesc</code>, <code>revisionDesc</code>) are always
        element names. Names prefixed with <code>model.</code> or <code>att.</code> (e.g. <ident
          type='class'
        >model.teiHeaderPart</ident> and <ident type='class'>att.typed</ident>) are always class names. In
        DTD language, classes are represented by parameter entities (<code>%model.teiHeaderPart;</code> in the
        above example); see further <ptr target='#ST' />.</p>
        <p>The RELAX NG pattern names generated by an ODD processor by default include a special prefix, the
        default value for which is set using the <att>prefix</att> attribute on <gi>schemaSpec</gi>.
        <!--or
<gi>moduleSpec</gi> as appropriate. --> The purpose of this is to ensure that the pattern name
        generated is uniquely identified as belonging to a particular schema, and thus avoid name clashes. For
        example, in a RELAX NG schema combining the TEI element <gi>ident</gi> with another element called
          <gi>ident</gi> from some other vocabulary, the former will be defined by a pattern called
          <code>TEI_ident</code> rather than simply <code>ident</code>. Most of the time, this behaviour is
        entirely transparent to the user; the one occasion when it is not will be where a content model
        (expressed using RELAX NG syntax) needs explicitly to reference either the TEI <gi>ident</gi> or the
        other one. In such a situation, the <att>autoPrefix</att> attribute on <gi>content</gi> may be used.
        For example, suppose that we wish to define a content model for <gi>term</gi> which permits either a
        TEI <gi>ident</gi> or the <gi>ident</gi> defined by some other vocabulary. A suitable content model
        would be generated from the following <gi>content</gi> element:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONT-egXML-ww' xml:lang='und' source='#UND'>
          <content autoPrefix='false'>
            <rng:choice>
              <rng:ref name='TEI_ident' />
              <rng:ref name='ident' />
            </rng:choice>
          </content>
        </egXML>
      </p>
      </div>
    </div>
    <div xml:id='TDTAGCONS'>
      <head>Additional Constraints</head>
      <p>In addition to the <gi>content</gi> element, a set of general <gi>constraintSpec</gi> elements can be
        used to express rules about the validity of an element. Like some other specification elements, they
        are identifiable (using the <att>ident</att> attribute) in order that a TEI customization may
        override, delete, or change them individually. Each <gi>constraintSpec</gi> can be expressed in any
        notation which is found useful; the notation used must be recorded using the <att>scheme</att>
        attribute.</p>
      <p>Schematron is an ISO standard (<ref target='#ISO-19757-3'>ISO/IEC 19757-3:2006</ref>) that defines a
        simple XML vocabulary for an <soCalled>assertion language</soCalled> which provides a powerful way of
        expressing constraints on the content of any XML document in addition to those provided by other
        schema languages. Such constraints can be embedded within a TEI schema specification — including
        a TEI customization specification — using the methods exemplified in this chapter.<note
        place='bottom'
      >Indeed, these <title>Guidelines</title> themselves include many additional constraints
        which are expressed in the ISO Schematron language using this mechanism. A conformant TEI document
        should respect these constraints, although automatic validation of them may not be possible for all
        processors.</note>
        An ODD processor will typically process any <gi>constraintSpec</gi> elements in a TEI
        specification whose <att>scheme</att> attribute indicates that they are expressed in Schematron to
        create an ISO Schematron schema which may be used to validate document instances. The ISO Schematron
        schema may be a free-standing document, or may be embedded in the RELAX NG schema output of the ODD
        processor.</p>
      <p>Constraints are generally used to model local rules which may be outside the scope of the target
        schema language. For example, in earlier versions of these Guidelines several constraints on the usage
        of the attributes of the TEI element <gi>relation</gi> were expressed informally as follows: <q>only
          one of the attributes <att>active</att> and <att>mutual</att> may be supplied; the attribute
          <att>passive</att> may be supplied only if the attribute <att>active</att> is supplied.</q>. In the
        current version of the Guidelines, constraint specifications expressed as Schematron rules have been
        added, as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-ah'>
        <constraintSpec ident='ref-or-key-or-name' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:relation'>
              <sch:assert
                test='@ref or @key or @name'
              >One of the attributes @name, @ref, or @key must be supplied.</sch:assert>
            </sch:rule>
          </constraint>
        </constraintSpec>

        <constraintSpec ident='active-mutual' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:relation'>
              <sch:report
                test='@active and @mutual'
              >Only one of the attributes @active and @mutual may be supplied.</sch:report>
            </sch:rule>
          </constraint>
        </constraintSpec>

        <constraintSpec ident='active-passive' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:relation'>
              <sch:report
                test='@passive and not(@active)'
              >the attribute @passive may be supplied only if the attribute @active is supplied.</sch:report>
            </sch:rule>
          </constraint>
        </constraintSpec>
      </egXML>
      </p>
      <p>Note that the <q>tei:</q> prefix needs to be bound to the TEI
      namespace using the Schematron language <gi scheme='Schematron'>ns</gi> element. This can be done using the
      <gi>constraintDecl</gi> element, which may appear in either the
      <gi>encodingDesc</gi> or <gi>schemaSpec</gi> element. A
      <gi>constraintDecl</gi> contains declarations specific to all
      the <gi>constraintSpec</gi> elements in the current TEI document
      whose <att>scheme</att> matches that of the
      <gi>constraintDecl</gi>.
        <egXML xmlns='http://www.tei-c.org/ns/Examples' source='#NONE'>
        <constraintDecl scheme='schematron' queryBinding='xslt3'>
          <sch:ns prefix='tei' uri='http://www.tei-c.org/ns/1.0' />
          <sch:ns prefix='xi' uri='http://www.w3.org/2001/XInclude' />
          <sch:let
            name='edition'
            value='substring-before( /*/tei:teiHeader//tei:editionStmt/tei:edition/@n, &apos;.&apos;)'
          />
          <sch:let name='uses_old_encoding' value='$edition cast as xs:integer lt 3' />
        </constraintDecl>
      </egXML>
      In this example the Schematron query language binding is set (to
      <val>xslt3</val>) for use by a Schematron processor, two
      namespace prefixes are bound to namespace URIs for later use within
      <gi>constraint</gi> elements, and the
      <code>$uses_old_encoding</code> variable is set (to either
      <code>true()</code> or <code>false()</code>) so that Schematron
      assertions elsewhere in the TEI document can easily test whether
      the edition number of the document being checked is 3 or more. (Presumably
      in this project there are minor encoding differences between the older
      and newer editions which do not merit an entirely different
      schema, but do merit the occasional different constraint.)</p>
      <p>The following two examples are written presuming that the
      <gi>constraintDecl</gi> above is in force, that is that the
      Schematron processor will use an <val>xslt3</val> binding, that
      <q>tei:</q> is bound to the TEI namespace, that <q>xi:</q> is
      bound to the XInclude namespace, and that the variable
      <code>$uses_old_encoding</code> is defined as a boolean. The
      first example models the constraint that a TEI <gi>div</gi> must
      contain either no subdivisions or at least two of them, with the
      added complication that larger subdivisions are provided as
      separate <name>sect<emph>NN</emph>.xml</name> files read in
      using XInclude:
        <egXML xmlns='http://www.tei-c.org/ns/Examples'>
        <constraintSpec ident='subclauses' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:div'>
              <sch:report
                test='count( tei:div | xi:include[ contains( @href, &apos;sect&apos;) ] ) eq 1'
              >If it contains any
                subdivisions, a division must contain at least two of them.</sch:report>
            </sch:rule>
          </constraint>
        </constraintSpec>
      </egXML>
      The second example demonstrates that Schematron rules are also useful
      where an application needs to enforce rules on attribute values,
      in this case checking that various types of <gi>title</gi> are provided
      in the TEI header:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-ew'>
        <constraintSpec ident='introtitle' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:teiHeader'>
              <sch:assert test='tei:fileDesc/tei:titleStmt/tei:title[@type=&apos;introductory&apos;]'>
                  An introductory component of the title is expected.
                </sch:assert>
            </sch:rule>
          </constraint>
        </constraintSpec>
        <constraintSpec ident='maintitle' scheme='schematron'>
          <constraint>
            <sch:rule context='tei:teiHeader[ $uses_old_encoding ]'>
              <sch:assert test='tei:fileDesc/tei:titleStmt/tei:title[@type eq &apos;main&apos;]'>
                  A main title must be supplied.
                </sch:assert>
            </sch:rule>
            <sch:rule context='tei:teiHeader[ not( $uses_old_encoding ) ]'>
              <sch:assert test='tei:fileDesc/tei:titleStmt/tei:title[ not( @type eq &apos;sub&apos; ) ]'>
                  A main title must be supplied.
                </sch:assert>
            </sch:rule>
          </constraint>
        </constraintSpec>
      </egXML>
      </p>
      <p>As a further example, Schematron may be used to enforce rules applicable to a TEI document which is
        going to be rendered into accessible HTML, for example to check that some sort of content is available
        from which the <att scheme='HTML'>alt</att> attribute of an HTML <gi scheme='HTML'>img</gi> can be
        created:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-wn'>
        <constraintSpec ident='alt' scheme='schematron'>
          <constraint>
            <sch:pattern id='altTags'>
              <sch:rule context='tei:figure'>
                <sch:assert test='tei:figDesc or tei:head'>
                    You should provide information in a &lt;figure> from
                    which we can construct an @alt attribute in HTML.
                  </sch:assert>
              </sch:rule>
            </sch:pattern>
          </constraint>
        </constraintSpec>
      </egXML>
         Schematron rules can also be used to enforce other HTML accessibility rules about tables; note here
        the use of a report and an assertion within one pattern:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-ym'>
        <constraintSpec ident='tables' scheme='schematron'>
          <constraint>
            <sch:pattern id='Tables'>
              <sch:rule context='tei:table'>
                <sch:assert
                  test='tei:head'
                >A &lt;table&gt; should have a caption, using a &lt;head&gt; element.</sch:assert>
                <sch:report test='parent::tei:body'>Do not use tables to lay out the document body.</sch:report>
              </sch:rule>
            </sch:pattern>
          </constraint>
        </constraintSpec>
      </egXML>
      </p>
      <p>Constraints can be expressed using any convenient language.
      The following example uses a pattern matching language called
      SPITBOL to express the requirement that title and author should
      be different. 
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDTAGCONS-egXML-gy'>
        <constraintSpec ident='title_ne_author' scheme='SPITBOL'>
          <constraint> (output = leq(title,author) "title and author cannot be the same") </constraint>
        </constraintSpec>
      </egXML>
        Note that the value of <att>scheme</att> is
        <val>SPITBOL</val>. In order to properly constrain and
        document the values of <att>scheme</att> used in their
        customization file, a project may wish to create a
        customization that (among other things) adds and explains this
        value for use in validating their customization file. Thus
        using schemes other than those provided for by the TEI
        (currently only <val>schematron</val>) may require somewhat
        more effort when creating a customization file. Such private
        schemes will generally be even more problematic on
        implementation of the constraints themselves, as it may
        require significant programming work. The TEI only provides
        this capability for the suggested value
        (<val>schematron</val>).</p>
    </div>
    <div type='div3' xml:id='TDATT'>
      <head>Attribute List Specification</head>
      <p>The <gi>attList</gi> element is used to document information about a collection of attributes, either
        within an <gi>elementSpec</gi>, or within a <gi>classSpec</gi>. An attribute list can be organized
        either as a group of attribute definitions, all of which are understood to be available, or as a
        choice of attribute definitions, of which only one is understood to be available. An attribute list
        may thus contain nested attribute lists.</p>
      <p>The attribute <att>org</att> is used to indicate whether its child <gi>attDef</gi> elements are all
        to be made available, or whether only one of them may be used. For example, the attribute list for the
        element <gi>moduleRef</gi> contains a nested attribute list to indicate that either the
          <att>include</att> or the <att>except</att> attribute may be supplied, but not both:
        <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='TDATT-egXML-op'
        xml:lang='und'
        valid='feasible'
        source='#UND'
      >
        <attList>
          <!-- other attribute definitions here -->
          <attList org='choice'>
            <attDef ident='include'>
              <!-- definition for the include attribute -->
            </attDef>
            <attDef ident='except'>
              <!-- definition for the except attribute -->
            </attDef>
          </attList>
        </attList>
      </egXML>
      </p>
      <p>The <gi>attDef</gi> element is used to document a single attribute, using an appropriate selection
        from the common elements already mentioned and the following <!--which are specific to attributes-->: <specList>
        <specDesc key='attDef' atts='usage' />
        <specDesc key='datatype' atts='minOccurs maxOccurs' />
        <specDesc key='dataRef' />
        <specDesc key='defaultVal' />
        <specDesc key='valDesc' />
        <specDesc key='valList' />
        <specDesc key='valItem' />
      </specList>
      </p>
      <p>The <gi>attList</gi> within an <gi>elementSpec</gi> is used to specify only the attributes which are
        specific to that particular element. Instances of the element may carry other attributes which are
        declared by the classes of which the element is a member. These extra attributes, which are shared by
        other elements, or by all elements, are specified by an <gi>attList</gi> contained within a
          <gi>classSpec</gi> element, as described in section <ptr target='#TDCLA' /> below.</p>
      <div type='div4' xml:id='TD-datatypes'>
        <head>Datatypes</head>
        <p>The <soCalled>datatype</soCalled> (i.e. the kind of value) for an attribute may be specified using
          the elements <gi>datatype</gi> and <gi>dataRef</gi>. A datatype may be defined in any of the
          following three ways: <list>
          <item>by reference to an existing TEI datatype definition, itself defined by a <gi>dataSpec</gi>;</item>
          <item>by use of its name in <ref target='#XSD2'>XML Schema
            Part 2: Datatypes Second Edition</ref>, the widely used
            datatype library maintained by the W3C as part of
            the definition of its schema language;</item>
          <item>by referencing its URI within some other datatype library.</item>
        </list> The TEI defines a number of datatypes, each with an identifier beginning
            <code>teidata.</code>, which are used in preference to the datatypes available natively from a
          target schema such as RELAX NG or W3C Schema since the facilities provided by different schema
          languages vary so widely. The TEI datatypes available are described in section <ptr
          target='#DTYPES'
        /> above. Note that each is, of necessity, mapped eventually to an externally defined datatype such
          as W3C Schema's <ident>text</ident> or <ident>name</ident>, possibly combined to give more
          expressivity, or constrained to a particular defined usage.</p>
        <p>It is possible to reference a W3C schema datatype directly using <att>name</att>. In this case, 
          the child <gi>dataFacet</gi> can be used instead of <att>restriction</att> to set W3C schema compliant 
          restrictions on the datatype. A <gi
        >dataFacet</gi> is particularly useful for restrictions that can be difficult to impose and to read as a 
          regular expression pattern. 
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TD-datatypes-egXML-wq' source='#UND'>
          <dataRef name='decimal'>
            <dataFacet name='maxInclusive' value='360.0' />
            <dataFacet name='minInclusive' value='-360.0' />
          </dataRef>
        </egXML>   
        Note that restrictions are either expressed with <att>restriction</att> or <gi>dataFacet</gi>, never both.</p>
        <p>A datatype may be used to constrain the textual content of
        an element, rather than the value of an attribute. But because
        they are intended for use in defining ranges of attribute
        values, datatypes may not contain elements or attributes.</p>
        <p>The attributes <att>minOccurs</att> and
        <att>maxOccurs</att> are available for the case where an
        attribute may take more than one value of the type
        specified. For example, the <att>columns</att> attribute of
        the <gi>layout</gi> element can have one or two non-negative
        integers as its value:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TD-datatypes-egXML-vm'>
          <attDef ident='columns'>
            <gloss xml:lang='en' versionDate='2007-06-12'>columns</gloss>
            <desc versionDate='2005-01-14' xml:lang='en'>specifies the number of columns per page</desc>
            <datatype minOccurs='1' maxOccurs='2'>
              <dataRef key='teidata.count' />
            </datatype>
            <remarks xml:lang='en' versionDate='2017-07-09'>
              <p>If a single number is given, all pages referenced
                have this number of columns. If two numbers are given,
                the number of columns per page varies between the
                values supplied. Where <att>columns</att> is omitted
                the number is assumed to be <val>1</val>.</p>
            </remarks>
          </attDef>
        </egXML>
           indicating that the <att>target</att> attribute may take any number of values, each being of the
          same datatype, namely the TEI data specification <ident>teidata.pointer</ident>. As is usual in XML,
          multiple values for a single attribute are separated by one or more white space characters. Hence,
          values such as <code>#a #b #c</code> or <code
        ><![CDATA[http://example.org
            http://www.tei-c.org/index.xml]]></code> may be supplied.
          <!-- add discussion of string vs multiple tokens? -->
        </p>
      </div>
      <div type='div4' xml:id='TDATTvs'>
        <head>Value Specification</head>
        <p>The <gi>valDesc</gi> element may be used to describe constraints on data content in an informal
          way: for example
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-hn'>
          <valDesc>must point to another <gi>align</gi>
              element logically preceding this one.</valDesc>
        </egXML>
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-yt'>
          <valDesc>Values should be Library of Congress
              subject headings.</valDesc>
        </egXML>
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-dn'>
          <valDesc>A bookseller's surname, taken from the list
              in <title>Pollard and Redgrave</title></valDesc>
        </egXML>
        </p>
        <p>Constraints expressed in this way are purely documentary; to enforce them, the
            <gi>constraintSpec</gi> element described in section <ptr target='#TDTAGCONS' /> must be used. For
          example, to specify that an imaginary attribute <att scheme='imaginary'>ageAtDeath</att> must take
          positive integer values less than 150, the datatype <ident type='datatype'>teidata.numeric</ident>
          might be used in combination with a <gi>constraintSpec</gi> such as the following:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-ua'>
          <attDef ident='ageAtDeath'>
            <desc>age in years at death</desc>
            <datatype>
              <dataRef key='teidata.count' />
            </datatype>
            <constraintSpec ident='lessThan150' scheme='schematron'>
              <constraint>
                <sch:rule context='@ageAtDeath'>
                  <sch:assert test='. le 150'>Age at death must be an integer less than 150.</sch:assert>
                </sch:rule>
              </constraint>
            </constraintSpec>
          </attDef>
        </egXML>
        </p>
        <p>The elements <gi>altIdent</gi>, <gi>equiv</gi>, <gi>gloss</gi> and <gi>desc</gi> may all be used in
          the same way as they are elsewhere to describe fully the meaning of a coded value, as in the
          following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-do'>
          <valItem ident='dub'>
            <altIdent xml:lang='fr'>dou</altIdent>
            <equiv name='unknown' />
            <gloss>dubious</gloss>
            <desc>used when the application of this element is doubtful or uncertain</desc>
          </valItem>
        </egXML>
        </p>
        <p>Where all the possible values for an attribute can be enumerated, the datatype
            <ident>teidata.enumerated</ident> should be used, together with a <gi>valList</gi> element
          specifying the values and their significance, as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-iy'>
          <valList type='closed'>
            <valItem ident='req'>
              <gloss>required</gloss>
            </valItem>
            <valItem ident='rec'>
              <gloss>recommended</gloss>
            </valItem>
            <valItem ident='opt'>
              <gloss>optional</gloss>
            </valItem>
          </valList>
        </egXML>
           Note the use of the <gi>gloss</gi> element here to explain the otherwise less than obvious meaning
          of the codes used for these values. Since this value list specifies that it is of type
            <val>closed</val>, only the values enumerated are legal, and an ODD processor will typically
          enforce these constraints in the schema fragment generated.</p>
        <p>The <gi>valList</gi> element can also be used to provide illustrative examples of the kinds of
          values expected without listing all of them. In such cases the <att>type</att> attribute will have
          the value <val>open</val>, as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDATTvs-egXML-bx'>
          <attDef ident='type' usage='opt'>
            <desc versionDate='2005-01-14' xml:lang='en'>characterizes the movement, for example as an
                entrance or exit.</desc>
            <desc versionDate='2007-12-20' xml:lang='ko'>예를 들어 입장 또는 퇴장과 같은, 이동의 특성을 기술한다.</desc>
            <datatype>
              <dataRef key='teidata.enumerated' />
            </datatype>
            <valList type='open'>
              <valItem ident='entrance'>
                <desc versionDate='2007-06-27' xml:lang='en'>character is entering the stage.</desc>
                <desc versionDate='2007-12-20' xml:lang='ko'>등장인물이 무대에 등장하고 있다.</desc>
              </valItem>
              <valItem ident='exit'>
                <desc versionDate='2007-06-27' xml:lang='en'>character is exiting the stage.</desc>
                <desc versionDate='2007-12-20' xml:lang='ko'>등장인물이 무대에서 퇴장하고 있다.</desc>
              </valItem>
              <valItem ident='onStage'>
                <desc versionDate='2007-07-04' xml:lang='en'>character moves on stage</desc>
                <desc versionDate='2007-12-20' xml:lang='ko'>등장인물이 무대에서 이동한다.</desc>
              </valItem>
            </valList>
          </attDef>
        </egXML>
           The datatype will be <ident type='datatype'>teidata.enumerated</ident> in either case.</p>
        <p>The <gi>valList</gi> or <gi>dataRef</gi> elements may also be used (as a child of the
            <gi>content</gi> element) to put constraints on the permitted content of an element, as noted at
            <ptr target='#TDTAGCONT' />. This use is not however supported by all schema languages, and is
          therefore not recommended if support for non-RELAX NG systems is a consideration.</p>
      </div>
      <!-- removed this section since it adds little to the existing examples, and we are likely to change list/@type values in the near future. removed discussion of alternated attributes also since it would be better done in pure ODD -->
      <!-- div type="div4" xml:id="TDATTex"><head>Examples</head>
<p>The following <gi>attList</gi> demonstrates some of the
possibilities; for more detailed examples, consult the tagged version of
the reference material in these Guidelines.

<egXML xmlns="http://www.tei-c.org/ns/Examples"><attList>
    <attDef ident="type">
      <desc>describes the form of the list.</desc>
      <datatype><rng:text xmlns:rng="http://relaxng.org/ns/structure/1.0"/></datatype>
      <defaultVal>simple</defaultVal>
      <valList type="semi">
        <valItem ident="ordered">
          <desc>list items are numbered or lettered. </desc>
        </valItem>
        <valItem ident="bulleted">
          <desc>list items are marked with a bullet or other 
                 typographic device. </desc>
        </valItem>
        <valItem ident="simple">
          <desc>list items are not numbered or bulleted.</desc>
        </valItem>
        <valItem ident="gloss">
          <desc>each list item glosses some term or
            concept, which is given by a label element preceding
           the list item.</desc>
        </valItem>
      </valList>
      <remarks>
        <p>The formal syntax of the element declarations allows
        <gi>label</gi> tags to be omitted from lists tagged <tag>list
        type="gloss"</tag>; this is however a semantic error.</p>
      </remarks>
    </attDef>
  </attList> </egXML>
 </p>
<p>In the following example, the <att>org</att> attribute is used to
indicate that instances of the element concerned may bear either a
<att scheme="imaginary">bar</att> attribute or a <att
scheme="imaginary">baz</att> attribute, but not both. The <att
scheme="imaginary">bax</att> attribute is always available: <egXML xml:lang="und"
xmlns="http://www.tei-c.org/ns/Examples"><attList>
<attDef ident="bax">
  <datatype>
    <rng:text/>
  </datatype>
 
</attDef>
<attList org="choice">
<attDef ident="bar">
  <datatype>
    <rng:text/>
  </datatype>

</attDef>
<attDef ident="baz">
  <datatype>
    <rng:text/>
  </datatype>
  
</attDef>
</attList>  
</attList>
</egXML>
</p>
</div-->
    </div>
    <div xml:id='TDPM'>
      <head>Processing Models</head>
      <p>As far as possible, the TEI defines elements and their attributes in a way which is entirely
        independent of their subsequent processing, since its intention is to maximize the reusability of
        encoded documents and their use in multiple contexts. Nevertheless, it can be very useful to specify
        one or more possible models for such processing, both to clarify the intentions of the encoder, and to
        provide default behaviours for a software engineer to implement when documents conforming to a
        particular TEI customization are processed. To that end, the following elements may be used to
        document one or more <term>processing models</term> for a given element. <specList>
        <specDesc key='model' />
        <specDesc key='modelGrp' />
        <specDesc key='modelSequence' />
      </specList>
      </p>
      <p>One or more of these elements may appear directly within an element specification to define the
        processing anticipated for that element, more specifically how it should be processed to produce the
        kind of output indicated by the <att>output</att> attribute. Where multiple such elements appear
        directly within an <gi>elementSpec</gi>, they are understood to document mutually exclusive processing
        models, possibly for different outputs or applicable in different contexts. Alternatively, the
          <gi>modelGrp</gi> element may be used to group alternative <gi>model</gi> elements intended for a
        single kind of output. The <gi>modelSequence</gi> element is provided for the case where a sequence of
        models is to be processed, functioning as a single unit.</p>
      <p>A processing model suggests how a given element may be transformed to produce one or more outputs.
        The model is expressed in terms of <term>behaviours</term> and <term>parameters</term>, using
        high-level formatting concepts familiar to software engineers and web designers, such as
          <soCalled>block</soCalled> or <soCalled>inline</soCalled>. As such, it has a different purpose from
        existing TEI mechanisms for documenting the appearance of source materials, such as the global
        attributes <att>rend</att>, <att>rendition</att> and <att>style</att>, described in sections <ptr
        target='#HD57-1'
      /> and <ptr target='#COHQW' />. It does not necessarily describe anything present in
        the original source, nor does it necessarily represent its original structure or semantics. A
        processing model is a template description, which may be used to simplify the task of producing or
        customizing the stylesheets needed by a formatting engine or any other form of processor.</p>
      <div type='div3' xml:id='TDPMPM'>
        <head>The TEI processing model</head>
        <p>The <gi>model</gi> element is used to document the processing model intended for a particular
          element in an abstract manner, independently of its implementation in whatever processing language
          is chosen. This is achieved by means of the following attributes and elements: <specList>
          <specDesc key='model' atts='predicate behaviour output useSourceRendition cssClass' />
          <specDesc key='outputRendition' atts='scope' />
        </specList> The mandatory <att>behaviour</att> attribute defines in broad terms how an element
          should be processed, for example as a block or as an inline element. The optional
            <att>predicate</att> attribute may be used to specify a subset of contexts in which this model
          should be applicable: for example, an element might be treated as a block element in some contexts,
          but not in others. The <att>output</att> attribute supplies a name for the output for which this
          model is intended, for example for screen display, for a printed reading copy, for a scholarly
          publication, etc. The way in which an element should be rendered is declared independently of its
          behaviour, using either the attribute <att>useSourceRendition</att> or the element
            <gi>outputRendition</gi>. These Guidelines recommend that <gi>outputRendition</gi> be expressed
          using the W3C Cascading Stylesheet Language (CSS), but other possibilities are not excluded. The
          particular language used may be documented by means of the <gi>styleDefDecl</gi> element described
          in <ptr target='#HD57-1a' />. <!-- version? reference ? -->
        </p>
      </div>
      <div type='div3' xml:id='TDPMOR'>
        <head>Output Rendition </head>
        <p>Here is a simple example of a processing model which might be included in the specification for an
          element such as <gi>hi</gi> or <gi>foreign</gi>. The intent is that these elements should be
          presented inline using an italic font.
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-xq'>
          <model behaviour='inline'>
            <outputRendition>font-style: italic;</outputRendition>
          </model>
        </egXML>
           If the <gi>rendition</gi> element, or the attributes <att>style</att>, <att>rend</att>, or
            <att>rendition</att> have already been used in the source document to indicate elements that were
          originally rendered in italic, and we wish simply to follow this in our processing, then there is no
          need to include an <gi>outputRendition</gi> element, and the attribute <att>useSourceRendition</att>
          could be used as follows:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-su' source='#UND'>
          <model behaviour='inline' useSourceRendition='true' />
        </egXML>
           Any rendition information present in the source document will be ignored unless the
            <att>useSourceRendition</att> attribute has the value <val>true</val>. If that is the case, then
          such information will be combined with any rendition information supplied by the
            <gi>outputRendition</gi> element. For example, using CSS, an element which appears in the source
          as follows
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-zu'>
          <hi style='font-weight:bold;'>this is in bold</hi>
        </egXML>
           would appear in bold and italic if processed by the following model
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOR-egXML-tr'>
          <model behaviour='inline' useSourceRendition='true'>
            <outputRendition>font-style: italic;</outputRendition>
          </model>
        </egXML>
        </p>
      </div>
      <div type='div3' xml:id='TDPMCC'>
        <head>CSS Class</head>
        <p>In a typical workflow processing TEI documents for display on the web, a system designer will often
          wish to use an externally defined CSS stylesheet. The <att>cssClass</att> attribute simplifies the
          task of maintaining compatibility amongst the possibly many applications using such a stylesheet and
          also enables a TEI application to specify the names of classes to be used for particular processing
          models. For example, supposing that the associated CSS stylesheet includes a CSS class called
            <ident>labeled-list</ident>, the following processing model might be used to request it be used
          for <gi>list</gi> elements containing a child <gi>label</gi> element:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMCC-egXML-pr' source='#UND'>
          <elementSpec ident='list' mode='change'>
            <model predicate='label' behaviour='list' cssClass='labeled-list'>
              <!-- ... -->
            </model>
          </elementSpec>
        </egXML>
        </p>
        <p>In the following example, a table will be formatted using renditional information provided in the
          source if that is available, or by an external stylesheet, using one of the CSS classes specified,
          if it is not:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMCC-egXML-zu' source='#UND'>
          <elementSpec mode='change' ident='table'>
            <!-- Preserve original rendition for tables which contain @rendition hints -->
            <model predicate='.//row/@rendition or .//cell/@rendition' behaviour='table' useSourceRendition='true' />
            <!-- Use bootstrap for default table styling -->
            <model behaviour='table' useSourceRendition='true' cssClass='table table-hover table-bordered' />
          </elementSpec>
        </egXML>
        </p>
        <p>As discussed further below, the input data available to a processing model is by default the
          content of the element being processed, together with its child nodes.</p>
        <!--  <p> From a workflow point of view, a web designer would usually prepare external CSS to
          style HTML output. To provide means to specify persistent class names that can be reused
          across models and for both static and dynamic content in a consistent way, a
            <att>cssClass</att> attribute is available on a <gi>model</gi>. Value passed via
            <att>cssClass</att> should contain a name, or multiple names, of CSS classes to be
          passed through to the output. It is understood that definitions for these class names will
          be provided in an external stylesheet.-->
        <!-- Just imagine you have to tell your designer to adjust all his neatly organised stuff to the arbitrary, non-telling class names produced by the PM.
          to specify persistent and human/designer-friendly class names to be passed through to the output
          the intention that designer can specify necessary styling in static css
          Also, in a real-world app you'll have a mix of static and dynamic content, and you want to reuse your classes for both in a consistent way.
           -->
        <!-- Here is an example of a processing model for table elements using <att>cssClass</att>. The
          intent is that if there are informations on source formatting preserved in
            <att>rendition</att> attributes on table rows or cells, these should be applied, but
          otherwise classes from Bootstrap framework should be used to provide pretty formatting for
          tables. <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec mode="change" ident="table">
              <!-\- Preserve original rendition for tables which contain @rendition hints -\->
              <model predicate=".//row/@rendition or .//cell/@rendition" behaviour="table"
                useSourceRendition="true"/>
              <!-\- Use bootstrap for default table styling -\->
              <model behaviour="table" useSourceRendition="true"
                cssClass="table table-hover table-bordered"/>
            </elementSpec>
          </egXML>
        </p>-->
      </div>
      <div type='div3' xml:id='TDPMMC'>
        <head>Model Contexts and Outputs</head>
        <p>Sometimes different processing models are required for the same element in different contexts. For
          example, we may wish to process the <gi>quote</gi> element as an inline italic element when it
          appears inside a <gi>p</gi> element, but as an indented block when it appears elsewhere. To achieve
          this, we need to change the specification for the <gi>quote</gi> element to include two
            <gi>model</gi> elements as follows:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMC-egXML-aq'>
          <elementSpec ident='quote' mode='change'>
            <model predicate='ancestor::p' behaviour='inline'>
              <outputRendition>font-style: italic;</outputRendition>
            </model>
            <model behaviour='block'>
              <outputRendition>left-margin: 2em;</outputRendition>
            </model>
          </elementSpec>
        </egXML>
           As noted above, these two models are mutually exclusive. The first processing model will be used
          only for <gi>quote</gi> elements which match the XPath expression given as value for the
            <att>predicate</att> attribute. All other element occurrences will use the second processing
          model.</p>
        <p>When, as here, multiple behaviours are required for the same element, it will often be the case
          that the appropriate processing will depend on the context. It may however be the case that the
          choice of an appropriate model will be made on the basis of the intended output. For example, we
          might wish to define quite different behaviours when a document is to be displayed on a mobile
          device and when it is to be displayed on a desktop screen. Different behaviours again might be
          specified for a print version intended for the general reader, and for a print version aimed at the
          technical specialist.</p>
        <p>The <gi>modelGrp</gi> element can be used to group together all the processing models which have in
          common a particular intended output, as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMC-egXML-cj'>
          <modelGrp output='mobile'>
            <model behaviour='inline' predicate='@rend=&apos;inline&apos;'>
              <outputRendition>font-size: 7pt;</outputRendition>
            </model>
            <model behaviour='block' predicate='@rend=&apos;block&apos;'>
              <outputRendition>text-color: red;</outputRendition>
            </model>
          </modelGrp>
          <modelGrp output='print'>
            <model behaviour='inline' predicate='@rend=&apos;inline&apos;'>
              <outputRendition>font-size: 12pt;</outputRendition>
            </model>
            <model behaviour='block' useSourceRendition='true' predicate='@rend=&apos;block&apos;'>
              <outputRendition>text-align: center;</outputRendition>
            </model>
          </modelGrp>
        </egXML>
        </p>
      </div>
      <div type='div3' xml:id='TDPMMB'>
        <head>Behaviours and their parameters</head>
        <p>In the examples above we have used without explanation or definition two simple
            <term>behaviours</term>: <ident>inline</ident> and <ident>block</ident>, but many other behaviours
          are possible. A list of recommended behaviour names forms part of the specification for the element
            <gi>model</gi>. A processing model can specify any named behaviour, some of which have additional
            <term>parameters</term>. The <ident>parameters</ident> of a <ident>behaviour</ident> resemble the
          arguments of a function in many programming languages: they provide names which can be used to
          distinguish particular parts of the input data available to the process used to implement the
          behaviour in question.</p>
        <p>The following elements are used to represent and to define parameters: <specList>
          <specDesc key='param' atts='name' />
          <specDesc key='paramList' />
          <specDesc key='paramSpec' />
        </specList></p>
        <p>By default, a processor implementing the TEI processing model for a particular element has
          available to it as input data the content of the element itself, and all of its children. One or
          more <gi>param</gi> elements may be supplied within a <gi>model</gi> element to specify
            <term>parameters</term> which modify this, either by selecting particular parts of the default
          input data, or by selecting data which would not otherwise be available. In either case, the value
          supplied for the parameter is given as an XPath expression, evaluated with respect to the element
          node being processed. An arbitrary name (defined in the corresponding <gi>paramSpec</gi>) is also
          supplied to a processor to identify each parameter.</p>
        <p>For example, an element such as the TEI <gi>ref</gi> element will probably be associated with a
          processing model which treats it as a hyperlink. But a hyperlink (in most implementations) often has
          two associated pieces of information: the address indicated, and some textual content serving to
          label the link . In HTML, the former is provided as value of the <att scheme='HTML'>href</att>
          element, and the latter by the content of an <gi scheme='HTML'>a</gi> element. In the following
          processing model we define a behaviour called <ident>link</ident>, which will use whatever is
          indicated by the parameter called <ident>uri</ident>
          <!--, and the latter by a parameter
          called <ident>content</ident>, both of which are -->
          to provide the former, while the latter is provided by the content of the <gi>ref</gi> element itself:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-uz' source='#UND'>
          <elementSpec ident='ref' mode='add'>
            <model behaviour='link'>
              <param name='uri' value='@target' />
              <param name='content' value='.' />
            </model>
          </elementSpec>
        </egXML>
           The <att>value</att> attribute of a <gi>param</gi> element supplies an XPath expression that
          indicates where the required value may be found. The context for this XPath is the element which is
          being processed; hence in this example, the <ident>uri</ident> parameter takes the value of the
            <att>target</att> attribute on the <gi>ref</gi> element being processed. The <ident>content</ident>
          parameter indicates that the content of that <gi
        >ref</gi> element should be provided as its value. (This parameter is not
          strictly necessary, since by default the whole content of the element being processed is always available to a processor, but
          supplying it in this way makes the procedure more explicit).
       </p>
        <p>All the parameters available for a given behaviour are defined as a part of the definition of the
          behaviour itself, as further discussed in section <ptr target='#TDPMDEF' /> below.</p>
        <p>As a further example, the TEI <gi>choice</gi> element requires a different behaviour for which the
          name <ident>alternate</ident> is proposed as in the following example:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-kh' source='#UND'>
          <elementSpec ident='choice' mode='change'>
            <model predicate='sic and corr' behaviour='alternate'>
              <param name='default' value='corr' />
              <param name='alternate' value='sic' />
            </model>
          </elementSpec>
        </egXML>
         The processing model shown here will be selected for processing a <gi>choice</gi> element which has both <gi
        >sic</gi> and <gi>corr</gi> child elements.
          The names <ident>default</ident> and <ident>alternate</ident> here are provided for convenience.
          The  <ident>default</ident> parameter provides the value of the child <gi>corr</gi> element, and the <ident
        >alternate</ident> 
            parameter will provide that of the child <gi>sic</gi> elements. If neither <gi
        >param</gi> element was supplied, both elements would
            still be available to an application, but the application would need to distinguish them for itself.
        </p>
        <p>A <gi>choice</gi> element might contain multiple corrections, each with differing values for their
            <att>cert</att> attribute. In the following processing model, we will accept as value of the <ident
        >default</ident> attribute only
            those child <gi>corr</gi> elements which have a value <val>high</val> for that attribute:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-db' source='#UND'>
          <elementSpec ident='choice' mode='change'>
            <model predicate='sic and corr' behaviour='alternate'>
              <param name='default' value='corr[@cert=&apos;high&apos;]' />
              <param name='alternate' value='sic' />
            </model>
          </elementSpec>
        </egXML>
        </p>
        <p>A <gi>choice</gi> element might contain several different pairs of alternate elements (<gi>abbr</gi>
          and <gi>expan</gi>, <gi>orig</gi> and <gi>reg</gi>, etc.) We might wish to group together a set of
          processing models for these, for example to determine which of the possible alternatives is
          displayed by default whenever a <gi>choice</gi> element is processed for output to the web:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMB-egXML-it' source='#UND'>
          <elementSpec ident='choice' mode='change'>
            <modelGrp output='web'>
              <model predicate='sic and corr' behaviour='alternate'>
                <param name='default' value='corr[@cert=&apos;high&apos;]' />
                <param name='alternate' value='sic' />
              </model>
              <model predicate='abbr and expan' behaviour='alternate'>
                <param name='default' value='expan[1]' />
                <param name='alternate' value='abbr' />
              </model>
              <model predicate='orig and reg' behaviour='alternate'>
                <param name='default' value='reg' />
                <param name='alternate' value='orig' />
              </model>
            </modelGrp>
          </elementSpec>
        </egXML>
        </p>
        <p>If nothing matches the XPath defining the value of a particular parameter (e.g. if in the above
          example there is no correction with <att>cert</att>=<val>high</val>) then the <ident>default</ident>
          parameter has no value. It is left to implementors to determine how null-valued parameters should be
          processed.</p>
      </div>
      <div type='div3' xml:id='TDPMOU'>
        <head>Outputs</head>
        <p>As noted above, the <att>output</att> attribute is used to associate particular processing models
          with a specific type of output. The following example documents a range of processing intentions for
          the <gi>date</gi> element, intended to cope with at least the following three situations:</p>
        <list rend='numbered'>
          <item>there is text inside the element, and the output is print; </item>
          <item>there is no text inside the element but there is a <att>when</att> attribute, and the output
            is print; </item>
          <item>there is a <att>when</att> attribute, there is text inside the element, and the output is
            web</item>
        </list>
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMOU-egXML-pf' source='#UND'>
          <elementSpec ident='date' mode='change'>
            <modelGrp output='print'>
              <model predicate='text()' behaviour='inline' />
              <model predicate='@when and not(text())' behaviour='inline'>
                <param name='content' value='@when' />
              </model>
            </modelGrp>
            <model output='web' predicate='@when' behaviour='alternate'>
              <param name='default' value='.' />
              <param name='alternate' value='@when' />
            </model>
          </elementSpec>
        </egXML>
        <p>For output to print we supply two processing models, one for the simplest case where the content of
          the <gi>date</gi> is to be treated as an inline element, and the other for the case where there is
          no content and the value of the <att>when</att> attribute is to be used in its place. This is
          specified by a parameter, called <ident>content</ident> in this example. For output to web, we use
          the <ident>alternate</ident> behaviour discussed in the previous section to indicate that by default
          the content of the element will be used, while retaining access to the value of the <att>when</att>
          attribute, this time via a parameter called <ident>alternate</ident>.</p>
      </div>
      <div xml:id='TDPMMS'>
        <head>Model sequence</head>
        <p> As well as being combined to form model groups, several models may be combined to form a
            <term>model sequence</term>. All of the individual components of a model sequence are understood
          to be applied, rather than considered to be mutually exclusive alternatives. For example, we might
          wish to define two different behaviours for a <gi>note</gi> element: the inline behaviour should be
          used to display the value of the note number (given by its <att>n</att> attribute), while a
          different behaviour (here called <ident>footnote</ident>) should be used to display the content of
          the element at a specified place, given by the parameter <ident>place</ident>. Because both of these
          actions are required, the two models are grouped by a <gi>modelSequence</gi> element:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMMS-egXML-ym' source='#UND'>
          <elementSpec ident='note' mode='change'>
            <modelSequence output='print'>
              <model behaviour='inline'>
                <param name='content' value='@n' />
              </model>
              <model behaviour='footnote'>
                <param name='place' value='&apos;foot&apos;' />
              </model>
            </modelSequence>
          </elementSpec>
        </egXML>
        </p>
        <p>The value of the parameter called <ident>place</ident> above is an XPath expression supplying an
          arbitrary string (<q>foot</q>), which is therefore quoted. It is left to implementors to validate or
          constrain the possible values for such expressions.</p>
      </div>
      <!-- another example would be nice -->
      <div xml:id='TDPMDEF'>
        <head>Defining a processing model</head>
        <p>The processing model for an element is defined using some combination of <gi>model</gi>,
            <gi>modelSequence</gi>, or <gi>modelGrp</gi> elements within the <gi
        >elementSpec</gi> element containing its specification.
          The processing to be carried out is defined by means of the behaviour specified for each
            <gi>model</gi> element, possibly supplying specified values for a number of named parameters. The
          parameters available for a given behaviour are specified using a number of <gi>param</gi> elements
          grouped together in a <gi>paramList</gi> element. This <gi>paramList</gi> is supplied within the
            <gi>valItem</gi> used to document and name the behaviour. Here for example is the <gi>valItem</gi>
          which defines the <ident>link</ident> behaviour presented above:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMDEF-egXML-jc'>
          <valItem ident='link'>
            <desc>create a hyperlink</desc>
            <paramList>
              <paramSpec ident='content'>
                <desc>supplies the location of some content describing the link</desc>
              </paramSpec>
              <paramSpec ident='uri'>
                <desc>supplies the location of the intended hyperlink</desc>
              </paramSpec>
            </paramList>
          </valItem>
        </egXML>
        </p>
        <p>Similarly the <gi>valItem</gi> which defines the behaviour named <ident
        >alternate</ident> includes specifications for two
          parameters: one also called <ident>alternate</ident> and the other called <ident>default</ident>
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMDEF-egXML-uc'>
          <valItem ident='alternate'>
            <desc versionDate='2015-08-21' xml:lang='en'>support display of alternative visualisations, for
                example by displaying the preferred content, by displaying both in parallel, or by toggling
                between the two.</desc>
            <paramList>
              <paramSpec ident='default'>
                <desc versionDate='2015-08-21' xml:lang='en'>supplies the location of the preferred
                    content</desc>
              </paramSpec>
              <paramSpec ident='alternate'>
                <desc versionDate='2015-08-21' xml:lang='en'>supplies the location of the alternative
                    content</desc>
              </paramSpec>
            </paramList>
          </valItem>
        </egXML>
        </p>
        <p>The suggested behaviours provided by the <gi>model</gi> element are informally defined using
          commonly understood terminology, but specific details of how they should be implemented are left to
          the implementor. Such decisions may vary greatly depending on the kind of processing environment,
          the kind of output envisaged, etc. The intention is to reduce as far as possible any requirement for
          the implementor to be aware of TEI-specific rules, and to maximize the ability of the ODD to express
          processing intentions without fully specifying an implementation.</p>
      </div>
      <div type='div3' xml:id='TDPMIP'>
        <head>Implementation of Processing Models</head>
        <p>As elsewhere in these Guidelines, the recommendations of this section are intended to be
          implementation-agnostic, not favouring any particular implementation method or technology. An
          implementor may choose, for example, whether to pre-process processing model specifications into a
          free standing <soCalled>pipeline</soCalled>, or to extract and process them dynamically during
          document processing. However, although implementors are generally free to interpret the processing
          model documentation according to their own requirements, some general assumptions underlie the
          recommendations made here: <list>
          <item>If a <gi>model</gi> element has no child <gi>param</gi> elements, the action specified by
              its behaviour should be applied to the whole element node concerned, including its child nodes
              of whatever type. If that behaviour requires distinguishing particular parts of the input, an
              implementation may choose either to make those distinctions itself, or to raise an error.</item>
          <item>If a <gi>model</gi> element has no <att>predicate</att> or <att>output</att> attribute then
              it is assumed to apply to all instances of the element defined in its parent
                <gi>elementSpec</gi> for all outputs. Otherwise its applicability depends on these
              attributes.</item>
          <item>Only one of the <gi
          >model</gi>s is to be applied for a particular instance of the element, except when they appear
              within a <gi>modelSequence</gi>
            </item>
          <item>A <soCalled
          >matching</soCalled> model is one where the element to be processed satisfies the XPath in the 
              <att>predicate</att> attribute of the <gi>model</gi> or <gi>modelSequence</gi> and the current 
              output method matches the method specified in the <att>output</att> attribute of the <gi>model</gi>, 
              <gi>modelSequence</gi>, or a containing <gi>modelGrp</gi>. A <gi>model</gi> or <gi>modelSequence</gi> 
              without a <att>predicate</att> always matches the element to be processed. A <gi>model</gi>, 
              <gi>modelGrp</gi>, or <gi>modelSequence</gi> without an <att
          >output</att> attribute matches any output method.</item>
          <item>Processing Model implementations must execute only the first matching <gi>model</gi> or 
              <gi>modelSequence</gi> in document order.</item>
          <item>If there are two or more <gi>model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att>output</att> attributes then the implementation should choose the
                <gi>model</gi> appropriate to the desired output. </item>
          <item>If there are two or more <gi>model</gi> elements provided for an <gi>elementSpec</gi> but
              they have different <att>predicate</att> attributes then the implementation should choose the
                <gi>model</gi> whose <att>predicate</att> provides the most specific context (where
                <term>specific</term> is understood in the same way as in XSLT) <!-- need reference -->
            </item>
        </list> In the following example, which shows part of the element specification for the <gi>head</gi>
          element, there are two <gi>model</gi> elements, one with and one without a <att>predicate</att>
          attribute:
          <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDPMIP-egXML-yn'>
          <model behaviour='inline' predicate='parent::list'>
            <desc versionDate='2015-03-02' xml:lang='en'>Model for list headings</desc>
            <!-- ... -->
          </model>
          <model behaviour='heading'>
            <desc versionDate='2016-03-02' xml:lang='en'>Default model for all headings.</desc>
            <!-- ... -->
          </model>
        </egXML>
          In this example, an implementation should use the first processing model only for <gi>head</gi>
          elements with a <gi>list</gi> element as parent; for all other <gi>head</gi> elements, the second
          processing model should be used.</p>
        <!--<p> Where the models are only distinguished by the <att>output</att> attribute, then the
          taret form of output should determine which <gi>model</gi> element is applicable. In the
          case of truly ambiguous rules, the implemntation is left to decide how to process these.
          To be clear, two <gi>model</gi> elements inside an <gi>elementSpec</gi> for the
            <gi>head</gi> element with no distinguishing <att>output</att> or <att>predicate</att>
          attributes are not necessarily an error, though an implementation may decide to treat it
          as such.</p>
        <p>This lightly specified implementation model should be interpreted as broadly similar to
          the processing model for XSLT.</p>
-->
        <!-- deleted the foregoing since it repeats points already made-->
        <specGrp xml:id='TDSG6' n='Elements for documenting processing models'>
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/model.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/modelSequence.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/modelGrp.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/outputRendition.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/paramList.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/paramSpec.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/param.xml' />
          <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/att.predicate.xml' />
        </specGrp>
      </div>
    </div>
  </div>
  <div type='div3' xml:id='TDCLA'>
    <head>Class Specifications</head>
    <p>The element <gi>classSpec</gi> is used to document either an <term>attribute class</term> or a
        <soCalled>model class</soCalled>, as defined in section <ptr target='#STEC' />. A corresponding
        <gi>classRef</gi> element may be used to select a specific named class from those available. <specList>
      <specDesc key='classSpec' atts='type ' />
      <specDesc key='classRef' atts='expand' />
      <specDesc key='attList' atts='org' />
    </specList>
    </p>
    <p>A model class specification does not list all of its members. Instead, its members declare that they
      belong to it by means of a <gi>classes</gi> element contained within the relevant <gi>elementSpec</gi>.
      This will contain a <gi>memberOf</gi> element for each class of which the relevant element is a member,
      supplying the name of the relevant class. For example, the <gi>elementSpec</gi> for the element
        <gi>hi</gi> contains the following:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-cb' xml:lang='und' source='#UND'>
      <classes>
        <memberOf key='model.hiLike' />
      </classes>
    </egXML>
       This indicates that the <gi>hi</gi> element is a member of the class with identifier <ident
      type='class'
    >model.hiLike</ident>. The <gi>classSpec</gi> element that documents this class contains
      the following declarations:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-sy'>
      <classSpec type='model' ident='model.hiLike'>
        <desc>groups phrase-level elements related to highlighting that have no specific semantics </desc>
        <classes>
          <memberOf key='model.highlighted' />
        </classes>
      </classSpec>
    </egXML>
       which indicate that the class <ident type='class'>model.hiLike</ident> is actually a member (or
      subclass) of the class <ident type='class'>model.highlighted</ident>.</p>
    <p>The function of a model class declaration is to provide another way of referring to a group of
      elements. It does not confer any other properties on the elements which constitute its membership.</p>
    <p>The attribute <att>type</att> is used to distinguish between <soCalled>model</soCalled> and
        <soCalled>attribute</soCalled> classes. In the case of attribute classes, the attributes provided by
      membership in the class are documented by an <gi>attList</gi> element contained within the
        <gi>classSpec</gi>. In the case of model classes, no further information is needed to define the class
      beyond its description, its identifier, and optionally any classes of which it is a member.</p>
    <p>When a model class is referenced in the content model of an element (i.e. by means of a
        <gi>classRef</gi> element within the <gi>content</gi> of an <gi>elementSpec</gi>), its meaning will
      depend on the value of its <att>expand</att> attribute.</p>
    <p>If this attribute is not specified, the <gi>classRef</gi> is interpreted to mean an alternated list of
      all the current members of the class named. For example, suppose that the members of the class <ident
      type='class'
    >model.hiLike</ident> are elements <gi>hi</gi>, <gi scheme='imaginary'>it</gi>, and <gi
      scheme='imaginary'
    >bo</gi>. Then a content model such as
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-cr' xml:lang='und' source='#UND'>
      <content>
        <classRef key='model.hiLike' />
      </content>
    </egXML>
      would be equivalent to the explicit content model:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-bz' xml:lang='und' source='#UND'>
      <content>
        <alternate>
          <elementRef key='hi' />
          <elementRef key='it' />
          <elementRef key='bo' />
        </alternate>
      </content>
    </egXML>
      (or, to use RELAX NG compact syntax,
      <code>( hi | it | bo )</code>).
      However, a content model of <code><![CDATA[<classRef
      expand="sequence"/>]]></code> would be equivalent to the
      following explicit content model:
      <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDCLA-egXML-zi' xml:lang='und' source='#UND'>
      <content>
        <sequence>
          <elementRef key='hi' />
          <elementRef key='it' />
          <elementRef key='bo' />
        </sequence>
      </content>
    </egXML>
      (or, in RELAX NG compact syntax,
    <code>( hi, it, bo )</code>).</p>
    <!-- <p>The following suffixes, appended with an underscore, can be given to a class name when it is referenced in a
        content model: <list type="gloss">
          <label>alternation</label>
          <item>members of the class are alternatives</item>
          <label>sequence</label>
          <item>members of the class are to be provided in sequence</item>
          <label>sequenceOptional</label>
          <item>members of the class may be provided, in sequence, but are optional</item>
          <label>sequenceOptionalRepeatable</label>
          <item>members of the class may be provided one or more times, in sequence, but are optional</item>
          <label>sequenceRepeatable</label>
          <item>members of the class must be provided one or more times, in sequence</item>
        </list>
      </p>
      <p>Thus a reference to <ident type="class">model.hiLike_sequenceOptional</ident> in a content model would be
        equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:optional>
              <rng:ref name="hi"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="it"/>
            </rng:optional>
            <rng:optional>
              <rng:ref name="bo"/>
            </rng:optional>
          </rng:zeroOrMore></egXML> A reference to <ident type="class">model.hiLike_sequenceRepeatable</ident> would
        however be equivalent to: <egXML xml:lang="und" xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:oneOrMore>
              <rng:ref name="hi"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="it"/>
            </rng:oneOrMore>
            <rng:oneOrMore>
              <rng:ref name="bo"/>
            </rng:oneOrMore>
          </rng:zeroOrMore></egXML> and a reference to <ident type="class"
          >model.hiLike_sequenceOptionalRepeatable</ident> would be equivalent to: <egXML xml:lang="und"
          xmlns="http://www.tei-c.org/ns/Examples">
          <rng:zeroOrMore xmlns:rng="http://relaxng.org/ns/structure/1.0">
            <rng:zeroOrMore>
              <rng:ref name="hi"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="it"/>
            </rng:zeroOrMore>
            <rng:zeroOrMore>
              <rng:ref name="bo"/>
            </rng:zeroOrMore>
          </rng:zeroOrMore></egXML></p>
      <p>The <soCalled>sequence</soCalled> in which members of a class appear in a content model when one of the
        sequence options is used is that in which the elements are declared.</p>
      <p>In principle, all these possibilities are available to any element making reference to any class. The
          <gi>classSpec</gi> element defining the class may however limit the possibilities by means of its
          <att>generate</att> attribute, which can be used to say that this particular model may only be referenced in a
        content model with the suffixes it specifies. For example, if the <gi>classSpec</gi> for <ident type="class"
          >model.hiLike</ident> took the form <tag>classSpec ident="model.hiLike" generate="sequence
          sequenceOptional"</tag> then a content model referring to (say) <ident type="class"
          >model.hiLike_sequenceRepeatable</ident> would be regarded as invalid by an ODD processor.</p>-->
    <p>An attribute class (a <gi>classSpec</gi> of <att>type</att>
      <val>atts</val>) contains an <gi>attList</gi> element which lists the attributes that all the members of
      that class inherit from it. For example, the class <ident type='class'>att.interpLike</ident> defines a
      small set of attributes common to all elements which are members of that class: those attributes are
      listed by the <gi>attList</gi> element contained by the <gi>classSpec</gi> for <ident
      type='class'
    >att.interpLike</ident>. When processing the documentation elements for elements which are members of
      that class, an ODD processor is required to extend the <gi>attList</gi> (or equivalent) for such
      elements to include any attributes defined by the <gi>classSpec</gi> elements concerned. There is a
      single global attribute class, <ident type='class'>att.global</ident>, to which some modules contribute
      additional attributes when they are included in a schema.</p>
    <specGrp xml:id='TDSG5' n='Element specification elements'>
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/content.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/att.repeatable.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/model.contentPart.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/sequence.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/alternate.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/interleave.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/constraintDecl.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/constraint.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/constraintSpec.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/attList.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/attDef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/attRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/datatype.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/dataRef.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/dataFacet.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/defaultVal.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/valDesc.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/valItem.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/valList.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/textNode.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/anyElement.xml' />
      <include xmlns='http://www.w3.org/2001/XInclude' href='../../Specs/empty.xml' />
    </specGrp>
  </div>
  <div type='div3' xml:id='TDENT'>
    <head>Macro Specifications</head>
    <p>The <gi>macroSpec</gi> element is used to declare and document predefined strings or patterns not
      otherwise documented by the elements described in this section. A corresponding <gi>macroRef</gi>
      element may be used to select a specific named pattern from those available. Patterns are used as a
      shorthand chiefly to describe common content models and datatypes, but may be used for any purpose. The
      following elements are used to represent patterns: <specList>
      <specDesc key='macroSpec' />
      <specDesc key='macroRef' atts='key' />
    </specList>
    </p>
  </div>
  <div xml:id='TDB1'>
    <head>Building a TEI Schema</head>
    <!-- this lot doesnt belong here -->
    <p>The specification elements, and some of their children, are all members of the <ident
      type='class'
    >att.identified</ident> class, from which they inherit the following attributes: <specList>
      <specDesc key='att.identified' atts='ident predeclare module' />
    </specList> This attribute class is a subclass of the <ident type='class'>att.combinable</ident> class
      from which it (and some other elements) inherits the following attribute: <specList>
      <specDesc key='att.combinable' atts='mode' />
    </specList> This attribute class, in turn, is a subclass of the <ident
      type='class'
    >att.deprecated</ident> class, from which it inherits the following attribute: <specList>
      <specDesc key='att.deprecated' atts='validUntil' />
    </specList> The <att>validUntil</att> attribute may be used to signal an intent to remove a construct
      from future versions of the schema being specified.</p>
    <xi:include href='../../Specs/att.combinable.xml' />
    <xi:include href='../../Specs/att.identified.xml' />
    <xi:include href='../../Specs/att.deprecated.xml' />
    <p>The <gi>elementSpec</gi>, <gi>attDef</gi> and <gi>schemaSpec</gi> specification elements also have an
      attribute which determines which namespace to which the object being created will belong. In the case of
        <gi>schemaSpec</gi>, this namespace is inherited by all the elements created in the schema, unless
      they have their own <att>ns</att>. <specList>
      <specDesc key='att.namespaceable' />
    </specList>
    </p>
    <xi:include href='../../Specs/att.namespaceable.xml' />
    <p>These attributes are used by an ODD processor to determine how declarations are to be combined to form
      a schema or DTD, as further discussed in this section.</p>
    <!-- end of this lot -->
    <div xml:id='TDbuild'>
      <head>TEI customizations</head>
      <p>As noted above, a TEI schema is defined by a <gi>schemaSpec</gi> element containing an arbitrary
        mixture of explicit declarations for objects (i.e. elements, classes, patterns, or macro
        specifications) and references to other objects containing such declarations (i.e. references to
        specification groups, or to modules). A major purpose of this mechanism is to simplify the process of
        defining user customizations, by providing a formal method for the user to combine new declarations
        with existing ones, or to modify particular parts of existing declarations.</p>
      <p>In the simplest case, a user-defined schema might just combine all the declarations from two
        nominated modules:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-kf' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='core' />
          <moduleRef key='linking' />
        </schemaSpec>
      </egXML>
         An ODD processor, given such a document, should combine the declarations which belong to the named
        modules, and deliver the result as a schema of the requested type. It may also generate documentation
        for the elements declared by those modules. No source is specified for the modules, and the schema
        will therefore combine the declarations found in the most recent release version of the TEI Guidelines
        known to the ODD processor in use.</p>
      <p>The value specified for the <att>source</att> attribute, when it is supplied as a URL, specifies any
        convenient location from which the relevant ODD files may be obtained. For the current release of the
        TEI Guidelines, a URL in the form
          <code>http://www.tei-c.org/Vault/P5/x.y.z/xml/tei/odd/p5subset.xml</code> may be used, where
          <code>x.y.z</code> represents the P5 version number, e.g. <code>1.3.0</code>. Alternatively, if the
        ODD files are locally installed, it may be more convenient to supply a value such as
          <val>../ODDs/p5subset.xml"</val>.
        <!--Returning to the above example, 
<egXML xml:lang="und"
       xmlns="http://www.tei-c.org/ns/Examples"><schemaSpec
                                                    ident="example" source="http://www.tei-c.org/release/xml/tei/odd/Source/Guidelines/fr/guidelines-en.xml">
<moduleRef key="core"/>
<moduleRef key="linking"/>
</schemaSpec></egXML>
would have a similar effect, except that the French language source for the
most recent version of the Guidelines would be used instead.--></p>
      <p>The value for the <att>source</att> attribute may be any form of URI. A set of TEI-conformant
        specifications in a form directly usable by an ODD processor must be available at the location
        indicated. When no <att>source</att> value is supplied, an ODD processor may either raise an error or
        assume that the location of the current release of the TEI Guidelines is intended.</p>
      <p>If the source is specified in the form of a private URI, the form recommended is
          <code>aaa:x.y.z</code>, where <code>aaa</code> is a prefix indicating the markup language in use,
        and <code>x.y.z</code> indicates the version number. For example, <code>tei:1.2.1</code> should be
        used to reference release 1.2.1 of the current TEI Guidelines. When such a URI is used, it will
        usually be necessary to translate it before such a file can be used in blind interchange.</p>
      <p>The effect of a <gi>moduleRef</gi> element is to include in the schema all declarations provided by
        that module. This may be modified by means of the attributes <att>include</att> and <att>except</att>
        which allow the encoder to supply an explicit lists of elements from the stated module which are to be
        included or excluded respectively. For example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-zo' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='core' except='add del orig reg' />
          <moduleRef key='linking' include='linkGrp link' />
        </schemaSpec>
      </egXML>
         The schema specified here will include all the elements supplied by the core module except for
          <gi>add</gi>, <gi>del</gi>, <gi>orig</gi>, and <gi>reg</gi>. It will also include only the
          <gi>linkGrp</gi> and <gi>link</gi> elements from the linking module. </p>
      <p>Alternatively, the element <gi>elementRef</gi> may be used to indicate explicitly which elements are
        to be included in a schema. The same effect as the preceding example might thus be achieved by the
        following:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-ww' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='core' except='add del orig reg' />
          <elementRef key='linkGrp' />
          <elementRef key='link' />
        </schemaSpec>
      </egXML>
         Note that in this last case, there is no need to specify the name of the module from which the two
        element declarations are to be found; in the TEI scheme, element names are unique across all modules.
        The module is simply a convenient way of grouping together a number of related declarations.</p>
      <p>In the same way, a schema may select a subset of the attributes available in a specific class, 
      using the <gi>classRef</gi> element to point to an attribute class:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-oq' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='tei' />
          <!-- ... -->
          <classRef key='att.global.linking' include='corresp' />
          <!-- ... -->
        </schemaSpec>
      </egXML>
        Here, only the <att>corresp</att> attribute is included; the other attributes in the class
        are not available. The same effect can be achieved using <att>except</att>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-om' xml:lang='en' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='tei' />
          <!-- ... -->
          <classRef key='att.global.linking' except='copyOf exclude next prev sameAs select synch' />
          <!-- ... -->
        </schemaSpec>
      </egXML>
      </p>
      <p>A schema may also include declarations for new elements, as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-ys' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='header' />
          <moduleRef key='verse' />
          <elementSpec ident='soundClip'>
            <classes>
              <memberOf key='model.pPart.data' />
            </classes>
          </elementSpec>
        </schemaSpec>
      </egXML>
         A declaration for the element <gi scheme='imaginary'>soundClip</gi>, which is not defined in the TEI
        scheme, will be added to the output schema. This element will also be added to the existing TEI class
          <ident type='class'>model.pPart.data</ident>, and will thus be available in TEI conformant
        documents. Attributes from existing TEI classes could be added to the new element using <gi>attRef</gi>:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-de' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='header' />
          <moduleRef key='verse' />
          <elementSpec ident='soundClip'>
            <classes>
              <memberOf key='model.pPart.data' />
            </classes>
            <attList>
              <attRef class='att.global.source' key='source' />
            </attList>
          </elementSpec>
        </schemaSpec>
      </egXML>
        This will provide the <att>source</att> attribute from the <ident
        type='class'
      >att.global.source</ident> class on the new 
        <gi scheme='imaginary'>soundClip</gi> element.
      </p>
      <p>A schema might also include re-declarations of existing elements, as in the following example:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='TDbuild-egXML-wi' xml:lang='und' source='#UND'>
        <schemaSpec ident='example'>
          <moduleRef key='header' />
          <moduleRef key='teistructure' />
          <elementSpec ident='head' mode='change'>
            <content>
              <macroRef key='macro.xtext' />
            </content>
          </elementSpec>
        </schemaSpec>
      </egXML>
         The effect of this is to redefine the content model for the element <gi>head</gi> as plain text, by
        over-riding the <gi>content</gi> child of the selected <gi>elementSpec</gi>. The attribute
        specification <code>mode="change"</code> has the effect of over-riding only those children elements of
        the <gi>elementSpec</gi> which appear both in the original specification and in the new specification
        supplied above: <gi>content</gi> in this example. Note that if the value for <att>mode</att> were
          <val>replace</val>, the effect would be to replace all children elements of the original
        specification with the children elements of the new specification, and thus (in this example) to
        delete all of them except <gi>content</gi>.</p>
      <p>A schema may not contain more than two declarations for any given component. The value of the
          <att>mode</att> attribute is used to determine exactly how the second declaration (and its
        constituents) should be combined with the first. The following table summarizes how a processor should
        resolve duplicate declarations; the term <term>identifiable</term> refers to those elements which can
        have a <att>mode</att> attribute: <table xml:id='TDbuild-table-ue'>
        <row role='label'>
          <cell>mode value</cell>
          <cell>existing declaration</cell>
          <cell>effect</cell>
        </row>
        <row>
          <cell>add</cell>
          <cell>no</cell>
          <cell>add new declaration to schema; process its children in add mode</cell>
        </row>
        <row>
          <cell>add</cell>
          <cell>yes</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>replace</cell>
          <cell>no</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>replace</cell>
          <cell>yes</cell>
          <cell>retain existing declaration; process new children in replace mode; ignore existing
              children</cell>
        </row>
        <row>
          <cell>change</cell>
          <cell>no</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>change</cell>
          <cell>yes</cell>
          <cell>process identifiable children according to their modes; process unidentifiable children in
              replace mode; retain existing children where no replacement or change is provided </cell>
        </row>
        <row>
          <cell>delete</cell>
          <cell>no</cell>
          <cell>raise error</cell>
        </row>
        <row>
          <cell>delete</cell>
          <cell>yes</cell>
          <cell>ignore existing declaration and its children</cell>
        </row>
      </table>
      </p>
    </div>
    <div type='div3' xml:id='ST-aliens'>
      <head>Combining TEI and Non-TEI Modules</head>
      <p>In the simplest case, all that is needed to include a non-TEI module in a schema is to reference its
        RELAX NG source using the <att>url</att> attribute on <gi>moduleRef</gi>. The following specification,
        for example, creates a schema in which declarations from the non-TEI module <ident
        type='file'
      >svg11.rng</ident> (defining Standard Vector Graphics) are included. To avoid any risk of name
        clashes, the schema specifies that all TEI patterns generated should be prefixed by the string "TEI_".
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='ST-aliens-egXML-oe' xml:lang='und' source='#UND'>
        <schemaSpec prefix='TEI_' ident='testsvg' start='TEI svg'>
          <moduleRef key='header' />
          <moduleRef key='core' />
          <moduleRef key='tei' />
          <moduleRef key='textstructure' />
          <moduleRef url='svg11.rng' />
        </schemaSpec>
      </egXML>
      </p>
      <p>This specification generates a single schema which might be used to validate either a TEI document
        (with the root element <gi>TEI</gi>), or an SVG document (with a root element <gi>svg:svg</gi>), but
        would <emph>not</emph> validate a TEI document containing <gi>svg:svg</gi> or other elements from the
        SVG language. For that to be possible, the <gi>svg:svg</gi> element must become a member of a TEI
        model class (<ptr target='#STEC' />), so that it may be referenced by other TEI elements. To achieve
        this, we modify the last <gi>moduleRef</gi> in the above example as follows:
        <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='ST-aliens-egXML-bm' xml:lang='und' source='#UND'>
        <moduleRef url='svg11.rng'>
          <content>
            <rng:define name='TEI_model.graphicLike' combine='choice'>
              <rng:ref name='svg' />
            </rng:define>
          </content>
        </moduleRef>
      </egXML>
      </p>
      <p>This states that when the declarations from the <ident type='file'>svg11.rng</ident> module are
        combined with those from the other modules, the declaration for the model class <ident
        type='class'
      >model.graphicLike</ident> in the TEI module should be extended to include the element
          <gi>svg:svg</gi> as an alternative. This has the effect that elements in the TEI scheme which define
        their content model in terms of that element class (notably <gi>figure</gi>) can now include it. A
        RELAX NG schema generated from such a specification can be used to validate documents in which the TEI
          <gi>figure</gi> element contains any valid SVG representation of a graphic, embedded within an
          <gi>svg:svg</gi> element.</p>
      <!-- add something on @base attribute ? -->
    </div>
    <div type='div2' xml:id='TD-LinkingSchemas'>
      <head>Linking Schemas to XML Documents</head>
      <p>Schemas can be linked to XML documents by means of the <tag type='pi'>?xml-model?</tag> processing
        instruction described in the W3C Working Group Note <title level='m'>Associating Schemas with XML
          documents</title> (<ptr target='https://www.w3.org/TR/xml-model/' />). <tag
        type='pi'
      >?xml-model?</tag> can be used for any type of schema, and may be used for multiple schemas: <eg
        xml:space='preserve'
      ><![CDATA[<?xml-model href="tei_tite.rng" type="application/xml" ?>
<?xml-model href="checkLinks.sch" type="application/xml" schematypens="http://purl.oclc.org/dsdl/schematron" ?>
<?xml-model href="tei_tite.odd" type="application/tei+xml" schematypens="http://www.tei-c.org/ns/1.0" ?>]]></eg>
        This example includes a standard RELAX NG schema, a Schematron schema which might be used for checking
        that all pointing attributes point at existing targets, and also a link to the TEI ODD file from which
        the RELAX NG schema was generated. See also <ptr target='#HDSCHSPEC' /> for details of another method
        of linking an ODD specification into your file by including a <gi>schemaSpec</gi> element in
          <gi>encodingDesc</gi>.</p>
    </div>
  </div>
  <div type='div2' xml:id='TDformal'>
    <head>Module for Documentation Elements</head>
    <p>The module described in this chapter makes available the following components:
    <moduleSpec xml:id='DTDDTD' ident='tagdocs'>
      <idno type='FPI'>Documentation Elements</idno>
      <desc xml:lang='en' versionDate='2019-07-07'>Documentation of TEI and other XML markup languages</desc>
      <desc xml:lang='fr' versionDate='2018-07-12'>Éléments de déclaration d’un modèle</desc>
      <desc xml:lang='zh-TW' versionDate='2018-07-12'>TEI模組說明</desc>
      <desc xml:lang='it' versionDate='2018-07-12'>Documentazione dei moduli TEI</desc>
      <desc xml:lang='pt' versionDate='2018-07-12'>Documentação dos módulos TEI</desc>
      <desc xml:lang='ja' versionDate='2018-07-12'>タグ定義モジュール</desc>
    </moduleSpec>
    The selection and combination of modules to form a TEI schema is
    described in <ptr target='#STIN' />.</p>
    <p>The elements described
    in this chapter are all members of one of three classes: <ident type='class'>model.oddDecl</ident>, <ident
      type='class'
    >model.oddRef</ident>, or <ident type='class'>model.phrase.xml</ident>, with the exceptions of
    <gi>schemaSpec</gi> (a member of <ident type='class'>model.divPart</ident>) and both <gi>eg</gi> and <gi>egXML</gi>
    (members of <ident type='class'>model.common</ident> and <ident
      type='class'
    >model.egLike</ident>). All of these classes are
    declared along with the other general TEI classes, in the basic
    structure module documented in <ptr target='#ST' />.</p>
    <p>In addition, some elements are members of the <ident
      type='class'
    >att.identified</ident> class, which is documented in
    <ptr target='#TDbuild' /> above.</p>
    <specGrp>
      <specGrpRef target='#TDSG1' />
      <specGrpRef target='#TDSG2' />
      <specGrpRef target='#TDSG3' />
      <specGrpRef target='#TDSG4' />
      <specGrpRef target='#TDSG5' />
    </specGrp>
  </div>
</div>

`````
