# externals/tei/P5/Source/Guidelines/en/ST-Infrastructure.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1781,11 +1781,9 @@
       Macros are used in two ways in the TEI scheme: to stand for frequently-encountered content
       models, or parts of content models (<ptr
         target="#STECST"
       />); and to stand for attribute
-      datatypes (<ptr
-        target="#DTYPES"
-      />).<!--Macros are implemented
+      datatypes (<ptr target="#DTYPES" />).<!--Macros are implemented
 as patterns in the RELAX NG schema fragments, and as parameter
 entities in the XML DTD fragments.--></p>
     <div type="div3" xml:id="STECST">
       <head>Standard Content Models</head>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:xi="http://www.w3.org/2001/XInclude"
  type="div1"
  xml:id="ST"
  n="3"
>
  <head>The TEI Infrastructure</head>
  <p
  >This chapter describes the infrastructure for the encoding scheme defined by these Guidelines.
    It introduces the conceptual framework within which the following chapters are to be understood,
    and the means by which that conceptual framework is implemented. It assumes some familiarity
    with XML and XML schemas (see chapter <ptr
      target="#SG"
    />) but is intended to be accessible to
    any user of these Guidelines. Other chapters supply further technical details, in particular
    chapter <ptr
      target="#TD"
    /> which describes the XML schema used to express these Guidelines
    themselves, and chapter <ptr
      target="#USE"
    /> which combines a discussion of modification and
    conformance issues with a description of the intended behaviour of an ODD processor; these
    chapters should be read by anyone intending to implement a new TEI-based system.</p>
  <p>The TEI encoding scheme consists of a number of <term
    >modules</term>, each of which declares
    particular XML elements and their attributes. Part of an element's declaration includes its
    assignment to one or more element <term
    >classes</term>. Another part defines its possible
    content and attributes with reference to these classes. This indirection gives the TEI system
    much of its strength and its flexibility. Elements may be combined more or less freely to form a
      <term
    >schema</term> appropriate to a particular set of requirements. It is also easy to add
    new elements which reference existing classes or elements to a schema, as it is to exclude some
    of the elements provided by any module included in a schema.</p>
  <p
  >In principle, a TEI schema may be constructed using any combination of modules. However,
    certain TEI modules are of particular importance, and should always be included in all but
    exceptional circumstances: the module <ident
      type="module"
    >tei</ident> described in the present
    chapter is of this kind because it defines classes, macros, and datatypes which are used by all
    other modules. The <ident
      type="module"
    >core</ident> module, defined in chapter <ptr
      target="#CO"
    /> contains declarations for elements and attributes which are likely to be needed
    in almost any kind of document, and is therefore recommended for global use. The <ident
      type="module"
    >header</ident> module defined in chapter <ptr target="#HD" /> provides
    declarations for the metadata elements and attributes constituting the TEI header, a component
    which is required for TEI conformance, while the <ident
      type="module"
    >textstructure</ident>
    module defined in chapter <ptr
      target="#DS"
    /> declares basic structural elements needed for the
    encoding of most book-like objects. Most schemas will therefore need to include these four
    modules.<!--, but are free to mix and match them
with others.--></p>
  <p
  >The specification for a TEI schema is itself a TEI document, using elements from the module
    described in chapter <ptr
      target="#TD"
    />: we refer to such a document informally as an
      <term
    >ODD</term> document, from the design goal originally formulated for the system: <q
    >One
      Document Does it all</q>. Stylesheets for maintaining and processing ODD documents are
    maintained by the TEI, and these Guidelines are also maintained as such a document. As further
    discussed in <ptr
      target="#IM"
    />, an ODD document can be processed to generate a schema
    expressed using any of the three schema languages currently in wide use: the XML DTD language,
    the ISO RELAX NG language, or the W3C Schema language, as well as to generate documentation such
    as the <title>Guidelines</title> and their associated web site.</p>
  <p
  >The bulk of this chapter describes the TEI infrastructure module itself. Although it may be
    skipped at a first reading, an understanding of the topics addressed here is essential for
    anyone planning to take full advantage of the TEI customization techniques described in chapter
      <ptr target="#MD" />.</p>
  <p
  >The chapter begins by briefly characterizing each of the modules available in the TEI scheme.
    Section <ptr
      target="#STIN"
    /> describes in general terms the method of constructing a TEI schema
    in a specific schema language such as XML DTD language, RELAX NG, or W3C Schema.</p>
  <p
  >The next and largest part of the chapter introduces the attribute and element classes used to
    define groups of elements and their characteristics (section <ptr
      target="#STEC"
    />).</p>
  <p>Finally, section <ptr target="#STmacros" /> introduces the concept of <term
    >macros</term>, which
    are used to express some commonly used content models, and lists the <term
    >datatypes</term> used
    to constrain the range of legal values for TEI attributes (section <ptr
      target="#DTYPES"
    />). </p>
  <div type="div2" xml:id="STMA">
    <head>TEI Modules</head>
    <p
    >These Guidelines define several hundred elements and attributes for marking up documents of
      any kind. Each definition has the following components: <list
        rend="simple"
      >
        <item>a prose description</item>
        <item
        >a formal declaration, expressed using a special-purpose XML vocabulary defined by
          these Guidelines in combination with elements taken from the ISO schema language RELAX
          NG</item>
        <item>usage examples</item>
      </list></p>
    <p
    >Each chapter of these Guidelines presents a group of related elements, and also defines a
      corresponding set of declarations, which we call a <term
      >module</term>. All the definitions
      are collected together in the reference sections provided as an appendix. Formal declarations
      for a given chapter are collected together within the corresponding module. For convenience,
      each element is assigned to a single module, typically for use in some specific application
      area, or to support a particular kind of usage. A module is thus simply a convenient way of
      grouping together a number of associated element declarations. In the simple case, a TEI
      schema is made by combining together a small number of modules, as further described in
      section <ptr target="#STIN" /> below.</p>
      <p
    >The following table lists the modules defined by the current release of these Guidelines: 
      <table xml:id="tab-mods">
        <!-- following table generated by P5/Utilities/generate_module_table.xsl at 2024-11-16T16:54:39-05:00 -->
        <!-- based on P5 Version 4.9.0a. Last updated on 9th November 2024, revision 28371d145 -->
        <row role="label">
          <cell>Module name</cell>
          <cell>Where defined</cell>
          <cell>Formal public identifier</cell>
        </row>
        <row>
          <cell>tei</cell>
          <cell><ptr target="#ST" /></cell>
          <cell>TEI Infrastructure</cell>
        </row>
        <row>
          <cell>header</cell>
          <cell><ptr target="#HD" /></cell>
          <cell>Common Metadata</cell>
        </row>
        <row>
          <cell>core</cell>
          <cell><ptr target="#CO" /></cell>
          <cell>Common Core</cell>
        </row>
        <row>
          <cell>textstructure</cell>
          <cell><ptr target="#DS" /></cell>
          <cell>Default Text Structure</cell>
        </row>
        <row>
          <cell>gaiji</cell>
          <cell><ptr target="#WD" /></cell>
          <cell>Character and Glyph Documentation</cell>
        </row>
        <row>
          <cell>verse</cell>
          <cell><ptr target="#VE" /></cell>
          <cell>Verse</cell>
        </row>
        <row>
          <cell>drama</cell>
          <cell><ptr target="#DR" /></cell>
          <cell>Performance Texts</cell>
        </row>
        <row>
          <cell>spoken</cell>
          <cell><ptr target="#TS" /></cell>
          <cell>Transcribed Speech</cell>
        </row>
        <row>
          <cell>cmc</cell>
          <cell><ptr target="#CMC" /></cell>
          <cell>TEI-CMC</cell>
        </row>
        <row>
          <cell>dictionaries</cell>
          <cell><ptr target="#DI" /></cell>
          <cell>Dictionaries</cell>
        </row>
        <row>
          <cell>msdescription</cell>
          <cell><ptr target="#MS" /></cell>
          <cell>Manuscript Description</cell>
        </row>
        <row>
          <cell>transcr</cell>
          <cell><ptr target="#PH" /></cell>
          <cell>Transcription of Primary Sources</cell>
        </row>
        <row>
          <cell>textcrit</cell>
          <cell><ptr target="#TC" /></cell>
          <cell>Text Criticism</cell>
        </row>
        <row>
          <cell>namesdates</cell>
          <cell><ptr target="#ND" /></cell>
          <cell>Names, dates, persons and places</cell>
        </row>
        <row>
          <cell>figures</cell>
          <cell><ptr target="#FT" /></cell>
          <cell>Tables, Formulæ, Notated Music, Figures</cell>
        </row>
        <row>
          <cell>corpus</cell>
          <cell><ptr target="#CC" /></cell>
          <cell>Metadata for Language Corpora</cell>
        </row>
        <row>
          <cell>linking</cell>
          <cell><ptr target="#SA" /></cell>
          <cell>Linking, Segmentation, and Alignment</cell>
        </row>
        <row>
          <cell>analysis</cell>
          <cell><ptr target="#AI" /></cell>
          <cell>Analysis and Interpretation</cell>
        </row>
        <row>
          <cell>iso-fs</cell>
          <cell><ptr target="#FS" /></cell>
          <cell>Feature Structures</cell>
        </row>
        <row>
          <cell>nets</cell>
          <cell><ptr target="#GD" /></cell>
          <cell>Graphs, networks, and trees</cell>
        </row>
        <row>
          <cell>certainty</cell>
          <cell><ptr target="#CE" /></cell>
          <cell>Certainty and Uncertainty</cell>
        </row>
        <row>
          <cell>tagdocs</cell>
          <cell><ptr target="#TD" /></cell>
          <cell>Documentation Elements</cell>
        </row>
      </table>
    </p>
    <p
    >For each module listed above, the corresponding chapter gives a full description of the
      classes, elements, and macros which it makes available when it is included in a schema. Other
      chapters of these Guidelines explore other aspects of using the TEI scheme.</p>
  </div>
  <div type="div2" xml:id="STIN">
    <head>Defining a TEI Schema</head>
    <p
    >To determine that an XML document is valid (as opposed to merely well-formed), its structure
      must be checked against a schema, as discussed in chapter <ptr
        target="#SG"
      />. For a valid TEI
      document, this schema must be a conformant TEI schema, as further defined in chapter <ptr
        target="#CF"
      />. Local systems may allow their schema to be implicit, but for interchange
      purposes the schema associated with a document <emph
      >must</emph> be made explicit. The method
      of doing this recommended by these Guidelines is to provide explicitly or by reference a TEI
      schema specification against which the document may be validated.</p>
    <p
    >A TEI-conformant schema is a specific combination of TEI modules, possibly also including
      additional declarations that modify the element and attribute declarations contained by each
      module, for example to suppress or rename some elements. The TEI provides an
      application-independent way of specifying a TEI schema by means of the <gi
      >schemaSpec</gi>
      element defined in chapter <ptr
        target="#TD"
      />. The same system may also be used to specify a
      schema which extends the TEI by adding new elements explicitly, or by reference to other XML
      vocabularies. In either case, the specification may be processed to generate a formal schema,
      expressed in a variety of specific schema languages, such as XML DTD language, RELAX NG, or
      W3C Schema. These output schemas can then be used by an XML processor such as a validator or
      editor to validate or otherwise process documents. Further information about the processing of
      a TEI formal specification is given in chapter <ptr target="#USE" />.</p>
    <div type="div3" xml:id="STINsimpleExample">
      <head>A Simple Customization</head>
      <p
      >The simplest customization of the TEI scheme combines just the four recommended modules
        mentioned above. In ODD format, this schema specification takes this form: <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="STINsimpleExample-egXML-tv"
          xml:lang="und"
          source="#UND"
        >
          <schemaSpec ident="TEI-minimal" start="TEI">
            <moduleRef key="tei" />
            <moduleRef key="header" />
            <moduleRef key="core" />
            <moduleRef key="textstructure" />
          </schemaSpec>
        </egXML></p>
      <p
      >This schema specification contains references to each of four modules, identified by the
          <att>key</att> attribute on the <gi
        >moduleRef</gi> element. The schema specification
        itself is also given an identifier (<ident
        >TEI-minimal</ident>). An ODD processor will
        generate an appropriate schema from this set of declarations, expressed using the XML DTD
        language, the ISO RELAX NG language, the W3C Schema language, or in principle any other
        adequately powerful schema language. The resulting schema may then be associated with the
        document instance by one of a number of different mechanisms, as further described in
        chapter <ptr
          target="#SG"
        />. The start point (or root element) of document instances to be
        validated against the schema is specified by means of the <att
        >start</att> attribute.
        Further information about the processing of an ODD specification is given in <ptr
          target="#IM"
        />. </p>
    </div>
    <div type="div3" xml:id="STINlargerExample">
      <head>A Larger Customization</head>
      <p
      >These Guidelines introduce each of the modules making up the TEI scheme one by one, and
        therefore, for clarity of exposition, each chapter focusses on elements drawn from a single
        module. In reality, of course, the markup of a text will draw on elements taken from many
        different modules, partly because texts are heterogeneous objects, and partly because
        encoders have different goals. Some examples of this heterogeneity include: <list
          rend="bulleted"
        >
          <item
          >a text may be a collection of other texts of different types: for example, an
            anthology of prose, verse, and drama;</item>
          <item
          >a text may contain other smaller, embedded texts: for example, a poem or song
            included in a prose narrative;</item>
          <item
          >some sections of a text may be written in one form, and others in a different form:
            for example, a novel where some chapters are in prose, others take the form of
            dictionary entries, and still others the form of scenes in a play; </item>
          <item
          >an encoded text may include detailed analytic annotation, for example of rhetorical
            or linguistic features; </item>
          <item
          >an encoded text may combine a literal transcription with a diplomatic edition of the
            same or different sources; </item>
          <item
          >the description of a text may require additional specialized metadata elements, for
            example when describing manuscript material in detail.</item>
        </list></p>
      <p
      >The TEI provides mechanisms to support all of these and many other use cases. The
        architecture permits elements and attributes from any combination of modules to co-exist
        within a single schema. Within particular modules, elements and attributes are provided to
        support differing views of the <soCalled
        >granularity</soCalled> of a text, for example:
          <list rend="bulleted">
          <item>a definition of a corpus or collection as a series of <gi
            >TEI</gi> documents,
            sharing a common TEI header (see chapter <ptr
              target="#CC"
            />)</item>
          <item
          >a definition of composite texts which combine optional front- and back-matter with a
            group of collected texts, themselves possibly composite (see section <ptr
              target="#DSGRP"
            />)</item>
          <item>an element for the representation of <term
            >embedded texts</term>, where one
            narrative appears to <soCalled
            >float</soCalled> within another (see section <ptr
              target="#DSFLT"
            />)</item>
        </list></p>
      <p
      >Subsequent chapters of these Guidelines describe in detail markup constructs appropriate
        for these and many other possible features of interest. The markup constructs can be
        combined as needed for any given set of applications or project.</p>
      <p
      >For example, a project aiming to produce an ambitious digital edition of a collection of
        manuscript materials, to include detailed metadata about each source, digital images of the
        content, along with a detailed transcription of each source, and a supporting biographical
        and geographical database might need a schema combining several modules, as follows: <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="STINlargerExample-egXML-kg"
          source="#UND"
        ><schemaSpec ident="TEI-PROJECT" start="TEI">
            <moduleRef key="tei" />
            <moduleRef key="header" />
            <moduleRef key="core" />
            <moduleRef key="textstructure" />
            <moduleRef key="msdescription" />
            <!-- manuscript description -->
            <moduleRef key="transcr" />
            <!-- transcription of primary sources -->
            <moduleRef key="figures" />
            <!-- figures and tables -->
            <moduleRef key="namesdates" />
            <!-- names, dates, people, and places -->
          </schemaSpec></egXML></p>
      <p
      >Alternatively, a simpler schema might be used for a part of such a project: those preparing
        the transcriptions, for example, might need only elements from the <ident
          type="module"
        >core</ident>, <ident type="module">textstructure</ident>, and <ident
          type="module"
        >transcr</ident> modules, and might therefore prefer to use a simpler schema such as that
        generated by the following: <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="STINlargerExample-egXML-pz"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="TEI-TRANSCR" start="TEI">
            <moduleRef key="tei" />
            <moduleRef key="core" />
            <moduleRef key="textstructure" />
            <moduleRef key="transcr" />
          </schemaSpec></egXML>
      </p>
      <p
      >The TEI architecture also supports more detailed customization beyond the simple selection
        of modules. A schema may suppress elements from a module, suppress some of their attributes,
        change their names, or even add new elements and attributes. Detailed discussion of the kind
        of modification possible in this way is provided in <ptr
          target="#MD"
        /> and conformance
        rules relating to their application are discussed in <ptr
          target="#CF"
        />. These facilities
        are available for any schema language (though some features may not be available in all
        languages). The ODD language also makes it possible to combine TEI and non-TEI modules into
        a single schema, provided that the non-TEI module is expressed using the RELAX NG schema
        language (see further <ptr target="#ST-aliens" />).</p>
    </div>
  </div>
  <div type="div2" xml:id="STEC">
    <head>The TEI Class System</head>
    <p
    >The TEI scheme distinguishes about five hundred different elements. To aid comprehension,
      modularity, and modification, the majority of these elements are formally classified in some
      way. Classes are used to express two distinct kinds of commonality among elements. The
      elements of a class may share some set of attributes, or they may appear in the same locations
      in a content model. A class is known as an <term
      >attribute class</term> if its members share
      attributes, and as a <term
      >model class</term> if its members appear in the same locations. In
      either case, an element is said to <term
      >inherit</term> properties from any classes of which
      it is a member. </p>
    <p
    >Classes (and therefore elements which are members of those classes) may also inherit
      properties from other classes. For example, supposing that class A is a member (or a
        <term
      >subclass</term>) of class B, any element which is a member of class A will inherit not
      only the properties defined by class A, but also those defined by class B. In such a
      situation, we also say that class B is a <term
      >superclass</term> of class A. The properties of
      a superclass are inherited by all members of its subclasses. </p>
    <p
    >A basic understanding of the classes into which the TEI scheme is organized is strongly
      recommended and is essential for any successful customization of the system.</p>
    <div type="div2" xml:id="STECAT">
      <head>Attribute Classes</head>
      <p
      >An attribute class groups together elements which share some set of common attributes.
        Attribute classes are given names composed of the prefix <code
        >att.</code>, often followed
        by an adjective. For example, the members of the class <ident
          type="class"
        >att.canonical</ident> have in common a <att>key</att> and a <att
        >ref</att> attribute,
        both of which are inherited from their membership in the class rather than individually
        defined for each element. These attributes are said to be defined by (or inherited from) the
          <ident
          type="class"
        >att.canonical</ident> class. If another element were to be added to
        the TEI scheme for which these attributes were considered useful, the simplest way to
        provide them would be to make the new element a member of the <ident
          type="class"
        >att.canonical</ident> class. Note also that this method ensures that the attributes in
        question are always defined in the same way, taking the same default values etc., no matter
        which element they are attached to.</p>
      <p>Some attribute classes are defined within the <ident
          type="module"
        >tei</ident>
        infrastructural module and are thus globally available. Other attribute classes are specific
        to particular modules and thus defined in other chapters. Attributes defined by such classes
        will not be available unless the module concerned is included in a schema.</p>
      <p
      >The attributes provided by an attribute class are those specified by the class itself,
        either directly, or by inheritance from another class. For example, the attribute class
          <ident
          type="class"
        >att.pointing.group</ident> provides attributes <att>domains</att> and
          <att
        >targFunc</att> to all of its members. This class is however a subclass of the <ident
          type="class"
        >att.pointing</ident> class, from which its members also inherit the
        attributes <att>target</att>, <att>targetLang</att> and <att
        >evaluate</att>. Members of the
        class <ident
          type="class"
        >att.pointing</ident> will thus have these three attributes, while
        members of the class <ident
          type="class"
        >att.pointing.group</ident> will have all five.</p>
      <p
      >Note that some modules define superclasses of an existing infrastructural class. For
        example, the global attribute class <ident
          type="class"
        >att.divLike</ident> makes attributes
          <att>org</att> and <att>sample</att> available, while the <ident
          type="class"
        >att.metrical</ident> class, which is specific to the <ident
          type="module"
        >verse</ident>
        module, provides attributes <att>met</att>, <att>real</att>, and <att
        >rhyme</att>. Because
          <ident
          type="class"
        >att.metrical</ident> is defined as a superclass of <ident
          type="class"
        >att.divLike</ident>, all five of these attributes are available to elements; the
        declaration for <ident
          type="class"
        >att.metrical</ident> adds its three attributes to the
        three already defined by <ident
          type="class"
        >att.divLike</ident> when the <ident
          type="module"
        >verse</ident> module is included in a schema. If, however, this module is
        not included in a schema, then the <ident
          type="class"
        >att.divLike</ident> class supplies
        only the two attributes first mentioned.</p>
      <p
      >Attributes specific to particular modules are documented along with the relevant module
        rather than in the present chapter. One particular attribute class, known as <ident
          type="class"
        >att.global</ident>, is common to all modules, and is therefore described in
        some detail in the next section. A full list of all attribute classes is given in <ptr
          target="#REF-CLASSES-ATTS"
        /> below. </p>
      <div type="div2" xml:id="STGA">
        <head>Global Attributes</head>
        <p
        >The following attributes are defined in the infrastructure module for every TEI element. <specList
          >
            <specDesc
              key="att.global"
              atts="xml:id n xml:lang rend style               rendition xml:base xml:space               source cert resp                "
            />
          </specList>
        </p>
        <p>Some of these attributes (specifically <att>xml:id</att>, <att
          >n</att>, <att>xml:lang</att>, 
          <att>xml:base</att> and <att
          >xml:space</att>) are provided by the <ident
            type="class"
          >att.global</ident> attribute class itself.
          The others are provided by one its subclasses <ident
            type="class"
          >att.global.rendition</ident>,
          <ident type="class">att.global.responsibility</ident>, or <ident
            type="class"
          >att.global.source</ident>.
          Their usage is discussed in the following subsections.</p><p
        >Several other globally-available
            attributes are defined by other subclasses of the <ident
            type="class"
          >att.global</ident> class. These 
          are provided by other modules, and are therefore discussed in the chapter discussing that module. 
          A brief summary table is provided in section <ptr
            target="#STGAothers"
          /> below.</p>
        <div xml:id="STGAid">
          <head>Element Identifiers and Labels</head>
          <p>The value supplied for the <att
            >xml:id</att> attribute must be a legal
              <term
            >name</term>, as defined in the World Wide Web Consortium's <ref
              target="https://www.w3.org/TR/REC-xml/"
            >XML Recommendation</ref>. This means that it
            must begin with a letter, or the underscore character (<q
            >_</q>), and contain no
            characters other than letters, digits, hyphens, underscores, full stops, and certain
            combining and extension characters.<note
              place="bottom"
            >The colon is also by default a
              valid name character; however, it has a specific purpose in XML (to indicate namespace
              prefixes), and may not therefore be used in any other way within a name.</note></p>
          <p>In XML names (and thus the values of <att
            >xml:id</att> in an XML TEI document)
            uppercase and lowercase letters are distinguished, and thus
              <mentioned>partTime</mentioned> and <mentioned
            >parttime</mentioned> are two distinctly
            different names, and could (though perhaps unwisely) be used to denote two different
            element occurrences.</p>
          <p
          >If two elements are given the same identifier, a validating XML parser will signal a
            syntax error. The following example, therefore, is <emph
            >not</emph> valid: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-pb"
              source="#STGA-eg-4"
              valid="false"
            >
&lt;p xml:id="PAGE1"&gt;&lt;q&gt;What's it going to be then, eh?&lt;/q&gt;&lt;/p&gt; 
&lt;p xml:id="PAGE1"&gt;There was me, that is Alex, and my three droogs, that is Pete,
Georgie, and Dim, ... &lt;/p&gt;</egXML>
          </p>
          <p
          >For a discussion of methods of providing unique identifiers for elements, see section
              <ptr target="#CORS2" />.</p>
          <p>The <att
            >n</att> attribute also provides an identifying name or number for an element,
            but in this case the information need not be a legal <att
            >xml:id</att> value. Its value
            may be any string of characters; typically it is a number or other similar enumerator or
            label. For example, the numbers given to the items of a numbered list may be recorded
            with the <att
            >n</att> attribute; this would make it possible to record errors in the
            numeration of the original, as in this list of chapters, transcribed from a faulty
            original in which the number 10 is used twice, and 11 is omitted: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-kz"
            ><list rend="numbered">
                <item n="1">About These Guidelines</item>
                <item n="2">A Gentle Introduction to XML</item>
                <item n="9">Verse</item>
                <item n="10">Drama</item>
                <item n="10">Spoken Materials </item>
                <item n="12">Dictionaries</item>
              </list></egXML> The <att
            >n</att> attribute may also be used to record non-unique names
            associated with elements in a text, possibly together with a unique identifier as in the
            following example: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-xf"
              source="#UND"
            ><div type="book" n="one" xml:id="TXT0101">
                <!-- ... -->
                <div type="stanza" n="xlii">
                  <!-- ... -->
                </div>
              </div></egXML>
          </p>
          <p
          >As noted above there is no requirement to record a value for either the
              <att>xml:id</att> or the <att
            >n</att> attribute. Any XML processor can identify the
            sequential position of one element within another in an XML document without any
            additional tagging. An encoding in which each line of a long poem is explicitly labelled
            with its numerical sequence such as the following <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-tg"
              xml:lang="und"
              source="#UND"
            ><l n="1"><!-- ... --></l>
              <l n="2"><!-- ... --></l>
              <l n="3"><!-- ... --></l>
              <!-- ... -->
              <l n="100"><!-- ... --></l>
            </egXML> is therefore probably redundant.</p>
        </div>
        <div xml:id="STGAla">
          <head>Language Indicators</head>
          <p>The <att
            >xml:lang</att> attribute indicates the natural language and writing system
            applicable to the content of a given element. If it is not specified, the value is
            inherited from that of the immediately enclosing element. As a rule, therefore, it is
            simplest to specify the base language of the text on the <gi
            >TEI</gi> element, and allow
            most elements to take the default value for <att
            >xml:lang</att>; the language of an
            element then need be explicitly specified only for elements in languages other than the
            base language. For this reason, it is recommended practice to supply a default value for
            the <att>xml:lang</att> attribute, either on the <gi
            >TEI</gi> root element, or on both
            the <gi>teiHeader</gi> and the <gi
            >text</gi> element. The latter is appropriate in the
            not uncommon case where the text element in a TEI document uses a different default
            language from that of the TEI header attached to it. Other language shifts in the source
            should be explicitly identified by use of the <att
            >xml:lang</att> attribute on an
            element at an appropriate level wherever possible. </p>
          <p
          >In the following example schematic, an English language TEI header is attached to an
            English language text: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-eq"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI xml:lang="en">
                <teiHeader>
                  <!-- ... -->
                </teiHeader>
                <text>
                  <!-- ... -->
                </text>
              </TEI></egXML>
          </p>
          <p
          >The same effect would be obtained by specifying the default language for both header
            and text: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-sr"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI>
                <teiHeader xml:lang="en">
                  <!-- ... -->
                </teiHeader>
                <text xml:lang="en">
                  <!-- ... -->
                </text>
              </TEI></egXML>
          </p>
          <p
          >The latter approach is necessary in the case where the two differ: for example, where
            an English language header is applied to a French text: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-nh"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI>
                <teiHeader xml:lang="en">
                  <!-- ... -->
                </teiHeader>
                <text xml:lang="fr">
                  <!-- ... -->
                </text>
              </TEI></egXML>
          </p>
          <p
          >The same principle applies at any hierarchic level. In the following example, the
            default language of the text is French, but one section of it is in German: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-uf"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI>
                <teiHeader xml:lang="en">
                  <!-- ... -->
                </teiHeader>
                <text xml:lang="fr">
                  <body>
                    <div>
                      <!-- chapter one is in French -->
                    </div>
                    <div xml:lang="de">
                      <!-- chapter two is in German -->
                    </div>
                    <div>
                      <!-- chapter three is French -->
                    </div>
                    <!-- ... -->
                  </body>
                </text>
              </TEI></egXML>
          </p>
          <p>Similarly, in the following example the <att
            >xml:lang</att> attribute on the
              <gi
            >term</gi> element allows us to record the fact that the technical terms used are
            Latin rather than English; no <att
            >xml:lang</att> attribute is needed on the <gi>q</gi>
            element, by contrast, because it is in the same language as its parent. <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-qi"
              source="#STGA-eg-10"
            ><p xml:lang="en">The
                constitution declares <q>that no bill of attainder or <term
                    xml:lang="la"
                  >ex post
                    facto</term> law shall be passed.</q> ...</p></egXML>
          </p>
          <p
          >Note that in cases where it is advisable or necessary to identify the language of the
            text that is pointed at, the (non-global) attribute <att
            >targetLang</att> should be
            used, for example in <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-kd"
              source="#UND"
            ><ptr
                target="../rêve_CA.xml"
                targetLang="fr"
              /></egXML> the pointer references text written in French.</p>
          <p>The values used for the <att>xml:lang</att> and <att
            >targetLang</att> attributes must
            be constructed in a particular way, using values from standard lists. See further <ptr
              target="#CHSH"
            />.</p>
          <p
          >Additional information about a particular language may be supplied in the
              <gi>language</gi> element within the header (see section <ptr
              target="#HD41"
            />).</p>
        </div>
        <div xml:id="STGAre">
          <head>Rendition Indicators</head>
          <p>The <att>rend</att>, <att>rendition</att>, and <att
            >style</att> attributes are all used
            to give information about the physical presentation of the text in the source. In the
            following example, <att
            >rend</att> is used to indicate that both the emphasized word and
            the proper name are printed in italics: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAre-egXML-ll"
              source="#STGA-eg-11"
            ><p> ... Their motives <emph rend="italics">might</emph> be pure
                and pious; but he was equally alarmed by his knowledge of the ambitious <name
                  rend="italics"
                >Bohemond</name>, and his ignorance of the Transalpine chiefs:
                ...</p></egXML> The same effect might be achieved using the <att
            >style</att>
            attribute, as follows: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAre-egXML-pn"
              source="#STGA-eg-11"
            ><p> ... Their motives <emph
                  style="font-style: italic"
                >might</emph> be pure and pious; but he was equally alarmed by his knowledge of
                the ambitious <name
                  style="font-style: italic"
                >Bohemond</name>, and his ignorance of
                the Transalpine chiefs: ...</p></egXML> If all or most <gi
            >emph</gi> and
              <gi
            >name</gi> elements are rendered in the text by italics, it will be more convenient
            to register that fact in the TEI header once and for all (using the <gi
            >rendition</gi>
            element discussed below) and specify a <att>rend</att> or <att
            >style</att> value only
            for any elements which deviate from the stated rendition. </p>
          <p>The main difference between <att>rend</att> attribute and <att
            >style</att> is that the
            value used for the former may contain one or more tokens from any vocabulary devised by
            the encoder, separated by space characters, whereas the value used for the latter must
            be a single string taken from a formally-defined style definition language such as CSS.
            The <att
            >rend</att> attribute values are sequence-indeterminate set of
            whitespace-separated tokens, whereas <att
            >style</att> values allow whitespace and
            sequence relationships as part of the formally-defined style definition language.</p>
          <p>The <gi>rendition</gi> element defined in <ptr
              target="#HD57"
            /> may be used to hold
            repeatedly-used format descriptions. A <gi
            >rendition</gi> element can then be associated
            with any element, either by default, or by means of the global <att
            >rendition</att>
            attribute. For example: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAre-egXML-xs"
            >
              <tagsDecl>
                <!-- define italic style using CSS, selecting it as default for emph and hi elements -->
                <rendition
                  xml:id="IT"
                  scheme="css"
                  selector="emph, hi"
                >font-style: italic;</rendition>
                <!-- define a serif font family, selecting it as default for the text element -->
                <rendition
                  xml:id="FontRoman"
                  scheme="css"
                  selector="text"
                >font-family: serif;</rendition>
              </tagsDecl>
              <!-- ... -->
              <text>
                <body>
                  <div>
                    <p rendition="#IT">
                      <!-- this paragraph uses the seriffed font, but is in italic-->
                    </p>
                    <p>
                      <!-- this paragraph uses the seriffed font, but is not in italic -->
                    </p>
                  </div>
                </body>
              </text>
            </egXML>
          </p>
          <p>The <att>rendition</att> attribute always points to one or more <gi
            >rendition</gi>
            elements, each of which defines some aspect of the rendering or appearance of the text
            in its original form. These details may most conveniently be described using a formal
            style definition language, such as CSS (<ptr
              target="#CSS1"
            />) or XSL-FO (<ptr
              target="#XSL11"
            />); in some other formal language developed for a specific project; or
            even informally in running prose. Although languages such as CSS and XSL-FO are
            generally used to describe document output to screen or print, they nonetheless provide
            formal and precise mechanisms for describing the appearance of source documents,
            especially print documents, but also many aspects of manuscript documents. For example,
            both CSS and XSL-FO provide mechanisms for describing typefaces, weight, and styles;
            character and line spacing; and so on.</p>
          <p>As noted above, the <att
            >style</att> attribute is provided for encoders wishing to
            describe the appearance of individual source elements using a language such as CSS
            directly rather than by reference to a <gi
            >rendition</gi> element. Its value may be any
            expression in the chosen formal style definition language. </p>
          <p
          >Formal definition languages such as CSS typically identity a series of
              <term
            >properties</term> (such as font-style or margin-left) for which
              <term
            >values</term> are specified. A sequence of such property-value pairs makes up a
            stylesheet. The TEI uses such languages simply to describe the appearance of a source
            document, rather than to control how it should be formatted. </p>
          <p
          >In the TEI scheme, it is possible to supply information about the appearance of
            elements within a source document in the following distinct ways: <list
              rend="numbered"
            >
            <item>One or more properties may be specified as the
            default for a set of elements (based on an external
            scheme, by default CSS), using <gi>rendition</gi> elements
            and their <att>selector</att> attributes;</item>
              <item
              >One or more properties may be specified for individual element occurrences,
                using the <att
                >rend</att> attribute with any convenient set of one or more
                sequence-indeterminate tokens; </item>
              <item
              >One or more properties may be specified for individual element occurrences,
                using the <att>rendition</att> attribute to point to <gi
                >rendition</gi> elements; </item>
              <item
              >One or more properties may be supplied explicitly for individual element
                occurrences, using the <att>style</att> attribute. </item>
            </list>
          </p>
          <p
          >If the same property is specified in more than one of the above ways, the one with the
            highest number in the list above is understood to be applicable. The resulting
            properties from each way are then combined to provide the full set of property-value
            pairs applicable to the given element, and (by default) to all of its children. </p>
          <p
          >For simplicity of processing, the same formal style definition should be used
            throughout; however, the architecture does permit this to be varied, by using the
              <att
            >scheme</att> attribute to indicate a different language for one or more
              <gi
            >rendition</gi> elements. Care should be taken to ensure that such values can be
            meaningfully combined. Similar considerations apply to the use of the <att
            >rend</att>
            attribute, if this is used in combination with either <att
            >rendition</att> or
              <att>style</att>. </p>
          <p
          >Note that these TEI attributes always describe the rendition or appearance of the
            source document, <emph
            >not</emph> intended output renditions, although often the two may
            be closely related. </p>
        </div>
        
     
        <div xml:id="STGAso">
          <head>Sources, certainty, and responsibility</head>
          <p>The <att
            >source</att> attribute is used to indicate the source of an element and its content, for example 
            by pointing to a bibliographic citation for a quotation to indicate the source from which it derives.  The target of the
            pointer may be an entry in a bibliographic list of some kind, or a pointer to a digital version of the source itself. </p>

            <p>As with other TEI pointers, the value of this attribute
            is expressed as any form of URI, for example an absolute
            URL, a relative URL, or a private scheme URI that is
            expanded to a relative or absolute URL as documented in a
            <gi>prefixDef</gi>. In the following typical example a
            relative <soCalled>bare name</soCalled> URL value is used
            to point to a <gi>bibl</gi> elsewhere in the bibliography
            of the document which contains a bibliographic source for
            the quotation itself:
              <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-yt"
            >
                <p>
                  <!-- ... -->
                  <quote source="#chicago-15_ed">Grammatical theories 
                    are in flux, and the more we learn, the less we 
                    seem to know.</quote>
                  <!-- ... -->
                </p>
                <!-- ... -->
                <bibl xml:id="chicago-15_ed"><title
                  level="m"
                >The Chicago Manual of Style</title>, 
                  <edition>15th edition</edition>. 
                  <pubPlace>Chicago</pubPlace>: 
                  <publisher>University of Chicago Press</publisher> 
                  (<date>2003</date>), 
                  <biblScope unit="page">p.147</biblScope>.
                </bibl>
              </egXML></p><p>
                Alternatively, the quotation might be directly linked to the online edition of this source using a full URI :            
                <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-vc"
            >
                  <p>
                    <!-- ... -->
                    <quote
                  source="http://www.chicagomanualofstyle.org/15/ch05/ch05_sec002.html"
                >Grammatical theories 
                      are in flux, and the more we learn, the less we 
                      seem to know.</quote>
                    <!-- ... -->
                  </p> </egXML>
              <!-- sadly there's a paywall here but the URI is valid -->
              </p>
          <p>The <att>source</att> attribute is
            also used on schema documentation elements such as <gi
            >schemaSpec</gi> or <gi>elementRef</gi> to indicate
            the location from which declarations for the components being defined may 
            be obtained by an ODD processor. For example, a customization wishing to include the <gi
            >p</gi> element specifically as it was in version 2.0.1 of TEI P5 would indicate the source for this on an <gi
            >elementRef</gi> element like
            the following:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-qw"
              source="#UND"
            >
              <elementRef key="p" source="tei:2.0.1" />
            </egXML>
            Here the value of the <att
            >source</att> attribute is provided using  
            private URI syntax, using a short cut predefined for the TEI Guidelines. More generally, an ODD customization can
            point to a URI from which a compiled version of any ODD can be downloaded. The above shortcut is equivalent to
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-bt"
              source="#UND"
            >
              <elementRef
                key="p"
                source="http://www.tei-c.org/Vault/P5/2.0.1/xml/tei/odd/p5subset.xml"
              />
            </egXML>  
            Elements such as <gi>moduleRef</gi> or <gi
            >elementRef</gi> can use the <att
            >source</att> attribute in this way to
            point to any previously compiled  set of TEI ODD specifications which are to be included in a schema,  as further 
            discussed in section <ptr target="#TDbuild" />       </p>
          
          <p>The <att
            >cert</att> attribute provides a method of indicating the encoder's certainty 
           concerning an intervention or interpretation represented by the markup. It is typically used where
           the encoder wishes to supply one or more possible corrections to a text, indicating the
           certainty they wish to attach to each, as in the following example:
       
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-zx"
              source="#pythonBrian"
            >
              Blessed are the <choice><sic>cheesemakers</sic><corr
                  cert="high"
                >peacemakers</corr><corr
                  cert="low"
                >placemakers</corr></choice>: 
for they shall be called the children of God.</egXML>
          The <att
            >cert</att> attribute will usually, as here, characterize the degree of certainty simply as <val
            >high</val>, <val>medium</val> or <val>low</val>. 
            In situations where a more detailed or nuanced indication is required, it can instead supply a probability value between <val
            >0</val> (minimal
            probability) and <val
            >1</val> (maximal probability). Other more sophisticated mechanisms are discussed in chapter <ptr
              target="#CE"
            />.
          </p>
          <p>The <att
            >resp</att> attribute is used to indicate the person or organization considered responsible  for some aspects
            of the information encoded by an element. For example, the preceding example might be revised as follows to indicate the editors responsible
            for the two corrections:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-at"
              source="#pythonBrian"
            >
            ... <corr cert="high" resp="#ed1">peacemakers</corr>
              <corr cert="low" resp="#ed2">placemakers</corr>...</egXML>
            When a more detailed or nuanced representation of responsibility is required, it is recommended that the element
            indicated by the <att
            >resp</att> attribute should not be a generic agent (for example a <gi
            >person</gi> or <gi>org</gi>) 
            but a more precise element such as <gi>respStmt</gi>, <gi
            >author</gi>, or <gi>editor</gi> which can document the 
            exact role played by the agent. In the following example, we indicate that the correction of <val
            >n</val> to <val>u</val>
            was made by a particular named transcriber:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-xh"
              source="#TAYLOR"
            >
              <!-- in the <text> ... -->
              <lg>
                <!-- ... -->
                <l>Punkes, Panders, baſe extortionizing 
                  sla<choice><sic>n</sic><corr
                      resp="#JENSJ"
                    >u</corr></choice>es,</l>
                <!-- ... -->
              </lg>
              <!-- in the <teiHeader> ... -->
              <!-- ... -->
              <respStmt xml:id="JENSJ">
                <resp>Transcriber</resp>
                <name>Janelle Jenstad</name>
              </respStmt>
            </egXML>
            Pointing to multiple <gi
            >respStmt</gi>s allows the encoder to specify clearly each of the roles played in part of a TEI file (creating, transcribing, encoding, editing, proofing etc.). 
           If appropriate, the <gi>name</gi> element inside a <gi
            >respStmt</gi> may also be associated with a more detailed <gi
            >person</gi>
            or <gi>org</gi> element using methods discussed in chapter <ptr
              target="#ND"
            />.</p>
        </div>
        
        <div xml:id="STGAba">
          <head>Evaluation of Links</head>
          <p
          >Several TEI elements carry attributes whose values are defined as <code
            >anyURI</code>,
            meaning that such attributes supply a link or pointer, typically expressed as a URL.
            Like other XML applications, the TEI allows use of a special attribute to set the
            context within which relative URLs are to be evaluated. The global attribute
              <att
            >xml:base</att> is defined as part of the XML specification and belongs to the XML
            namespace rather than the TEI namespace. We do not describe it in detail here: reference
            information about <att>xml:base</att> is provided by <ptr
              target="#XMLBASE"
            />
          </p>
          <p>In essence <att
            >xml:base</att> is used to set a context for all relative URLs within
            the scope of the element on which it is specified. For example: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAba-egXML-fd"
              source="#UND"
            >
              <body>
                <div xml:base="http://www.example.org/somewhere.xml">
                  <p><!--... -->
                    <ptr target="elsewhere.xml" />
                    <!--... -->
                  </p>
                </div>
                <div>
                  <p><!--... -->
                    <ptr target="elsewhere.xml" />
                    <!--... -->
                  </p>
                </div>
              </body></egXML>The first <gi
            >ptr</gi> element here is within the scope of a
              <gi>div</gi> which supplies a value for <att
            >xml:base</att>; its target is therefore
            to be found at <code
            >http://www.example.org/elsewhere.xml</code>. The second
              <gi>ptr</gi>, however, is within the scope of a <gi
            >div</gi> which does not change the
            default context, and its target is therefore a document in the same directory as the current
            document. </p>
          <p>The <att
            >xml:base</att> attribute is intended to enable the stable resolution of
            relative URIs in a document after that document's context may have changed (for example as a
            result of being embedded in another document via XInclude). Setting the <att
            >xml:base</att>
            simply as a way to allow encoders to write shorter URIs is not recommended. In
            particular, <att
            >xml:base</att> may cause ambiguity as to the referent of same-document
            references in the form <code>#id</code> (where <code
            >id</code> is an <att>xml:id</att>).
            <ref
              target="https://tools.ietf.org/html/rfc3986#section-4.4"
            >RFC 3986</ref> states that
            URIs of this type should not result in the loading of a different document. The RFC
            therefore assumes that such references are internal to the document in which they are located. 
            Using <att
            >xml:base</att> to denote arbitrary external bases while also using same-document 
            references may mean that software agents deal with these links in unexpected and
            inconsistent ways. Further discussion of this attribute and its effect on TEI linking methods 
            is provided in chapter <ptr target="#SA" />. </p>
        </div>
        <div xml:id="STGAxs">
          <head>XML Whitespace</head>
          <p>The global attribute <att
            >xml:space</att> provides a mechanism for indicating to
            systems processing an XML file how they should treat whitespace, that is, any sequences
            of consecutive tab (#x09), space (#x20), carriage return (#x0D) or linefeed (#x0A)
            characters. Like <att
            >xml:id</att> this attribute is defined as part of the XML
            specification and belongs to the XML namespace rather than the TEI namespace. Complete
            information about this attribute is provided by <ref
              target="https://www.w3.org/TR/REC-xml/#sec-white-space"
            >section 2.10 of the XML
              Specification</ref>; here we provide a summary of how its use affects users of the TEI
            scheme.</p>
          <p>The <att
            >xml:space</att> attribute has only two permitted values: <val
            >preserve</val>
            and <val
            >default</val>. The first indicates that whitespace in a text node—every
            carriage return, every tab, etc.—should be maintained as is when the document is
            processed. The second (which is implied when the attribute is not supplied), indicates
            that whitespace should be handled <soCalled
            >as appropriate</soCalled>. Exactly what is
            deemed appropriate is left unspecified by the XML Recommendation. </p>
          <p
          >These Guidelines assume one of two different ways of processing whitespace will apply
            in a given case, depending on an element's content model. For an element that can
            contain only other elements with no intervening non-whitespace characters, whitespace is
            considered to have no semantic significance, and should therefore be discarded by a
            processor. For example, in a <gi>choice</gi> element, such as <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAxs-egXML-yq"
            >
              <choice>
                <sic>1724</sic>
                <corr>1728</corr>
              </choice>
            </egXML> since non-whitespace text is not permitted between the <gi
            >choice</gi>
            start-tag and the <gi>sic</gi> tags or between the <gi
            >sic</gi> and <gi>corr</gi> tags,
            any whitespace found there has no significance and can be ignored completely by a
            processor.</p>
          <p>Similarly, the <gi
            >address</gi> element has a content model containing only elements:
            any punctuation or whitespace required between the lines of an address must therefore be
            supplied by the processor, as any whitespace present in the input document will be
            ignored. </p>
          <p
          >Elements with content models of this type are comparatively unusual in the TEI: a list
            of them is provided in the TEI release file <ident
              type="file"
            >stripspace.xsl.model</ident>, formatted there for use as an <gi
            >xsl:strip-space</gi>
            command for XSL stylesheets.</p>
          <p
          >Most TEI elements permit what is known as mixed-content: that is, they can contain both
            text and other elements. Here the assumption of these Guidelines is that whitespace will
            be normalized. This means that all space, carriage return, linefeed, and tab characters
            are converted into spaces, all consecutive spaces are then deleted and replaced by one
            space, and then space immediately after a start-tag or immediately before an end-tag is
            deleted. The result is that this encoding, <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAxs-egXML-co"
            >
              <persName>
                <forename>Edward</forename>
                <forename>George</forename>
                <surname type="linked">Bulwer-Lytton</surname>, <roleName
                >Baron Lytton of
                    <placeName>Knebworth</placeName>
                </roleName>
              </persName>
            </egXML> would be rendered as <q
            >Edward George Bulwer-Lytton, Baron Lytton of
              Knebworth</q>. The space before his name has been removed, a space is included between
            his forenames, the comma is preserved, and the newlines within his name have all been
            removed. </p>
          <!--
<p>The <gi>persName</gi> element is a mixed-content element; punctuation
such as the
comma in the above example lies outside any of the child elements. The
<gi>address</gi> element, on the other hand, is like <gi>list</gi> and
<gi>choice</gi>, a
structured element. (These three are included in stripspace.xsl.model.) No
punctuation is allowed outside the elements within <gi>address</gi>, and
the
presumed processing behavior is that any space between its components will
get removed. An application processing an <gi>address</gi> element is then
responsible for adding any necessary space or punctuation between the
components of the address. Treating a structured element as a
mixed-content
one, or vice versa, should be done with care. </p>
-->
          <p
          >If the default treatment described above is not appropriate for a mixed content
            element, the processing required may be described in the <gi
            >encodingDesc</gi> element
            of the TEI header, but generic XML processing tools may not take note of this. </p>
          <p>Alternatively, the <att
            >xml:space</att> attribute may be supplied with a value of
              <val
            >preserve</val> in order to indicate that every space, tab, carriage return and
            linefeed character found within that element in the document being processed is
            significant. Typically, the result of that processing will be to retain the whitespace
            characters in the output. Thus if the above example began <tag
            >persName
              xml:space="preserve"</tag>, the resulting text would most likely be rendered over five
            lines, indented, and with a blank line following. </p>
          <p>The <code
            >xml:space="preserve"</code> attribute is rarely used in TEI documents because
            such layout features are generally captured with less risk and more precision by using
            native TEI elements such as <gi>lb</gi> or <gi
            >space</gi>, or by using the renditional
            attributes described in section <ptr target="#STGAre" />.</p></div>
        <div xml:id="STGAothers"><head
          >Other Globally Available Attributes</head>
          <p
          >The following table lists for convenience other potentially available global attributes.
           The table specifies the name of the attribute class providing the attributes concerned, the module which must
           be included in a schema if the attributes are to be made available, and the section of these Guidelines
           where the class is discussed.
           <table xml:id="STGAothers-table-te">
             <row role="label"><cell>class name</cell><cell
                >module name</cell><cell>see further</cell></row>
             <row><cell>att.global.linking</cell><cell>linking</cell><cell><ptr
                    target="#SA"
                  /></cell></row>
             <row><cell>att.global.analytic</cell><cell>analysis</cell><cell
                ><ptr target="#AI" /></cell></row>             
             <row><cell>att.global.facs</cell><cell>transcr</cell><cell><ptr
                    target="#PHFAX"
                  /></cell></row> 
             <row><cell>att.global.change</cell><cell>transcr</cell><cell><ptr
                    target="#PH-changes"
                  /></cell></row> 
       </table>
         </p>
          <specGrp xml:id="DSTECAT" n="Attribute classes">
            <!--
                This specification group should contain all the
                attribute class specifications that are part of the
                "tei" module.

                The only true requirement is that the specification of
                a class (call it B) that is a member of another class
                (call it A) must be specified _after_ the class of
                which it is a member. That is, A must come before B.

                But we would like the list to be as readable as
                possible. Thus we specify the classes that are NOT
                members of another class first, in set 1. Then, in set
                2, we specify those classes that are a member of a
                class in set 1. Then, in set 3, we specify those that
                are a member of a class in set 2. (We have not needed
                a set 4 yet, but might someday.)

                Within each set classes are specified in alpahabetic
                order.
            -->

            <!-- set 1: those attr classes that are not members of another attr class -->
            <xi:include href="../../Specs/att.anchoring.xml" />

            <xi:include href="../../Specs/att.ascribed.xml" />
            <xi:include href="../../Specs/att.breaking.xml" />
            <xi:include href="../../Specs/att.cReferencing.xml" />
            <xi:include href="../../Specs/att.canonical.xml" />
            <xi:include href="../../Specs/att.citing.xml" />
            <xi:include href="../../Specs/att.cmc.xml" />
            <xi:include href="../../Specs/att.datable.custom.xml" />
            <xi:include href="../../Specs/att.datable.w3c.xml" />
            <xi:include href="../../Specs/att.datcat.xml" />
            <xi:include href="../../Specs/att.declarable.xml" />
            <xi:include href="../../Specs/att.declaring.xml" />
            <xi:include href="../../Specs/att.docStatus.xml" />
            <xi:include href="../../Specs/att.duration.w3c.xml" />
            <xi:include href="../../Specs/att.editLike.xml" />
            <xi:include href="../../Specs/att.edition.xml" />
            <xi:include href="../../Specs/att.fragmentable.xml" />
            <xi:include href="../../Specs/att.global.rendition.xml" />
            <xi:include href="../../Specs/att.global.responsibility.xml" />
            <xi:include href="../../Specs/att.global.source.xml" />
            <xi:include href="../../Specs/att.indentation.xml" />
            <xi:include href="../../Specs/att.internetMedia.xml" />
            <xi:include href="../../Specs/att.interpLike.xml" />
            <xi:include href="../../Specs/att.measurement.xml" />
            <xi:include href="../../Specs/att.milestoneUnit.xml" />
            <xi:include href="../../Specs/att.notated.xml" />
            <xi:include href="../../Specs/att.placement.xml" />
            <xi:include href="../../Specs/att.pointing.xml" />
            <xi:include href="../../Specs/att.ranging.xml" />
            <xi:include href="../../Specs/att.resourced.xml" />
            <xi:include href="../../Specs/att.scope.xml" />
            <xi:include href="../../Specs/att.scoping.xml" />
            <xi:include href="../../Specs/att.sortable.xml" />
            <xi:include href="../../Specs/att.spanning.xml" />
            <xi:include href="../../Specs/att.styleDef.xml" />
            <xi:include href="../../Specs/att.tableDecoration.xml" />
            <xi:include href="../../Specs/att.typed.xml" />
            <xi:include href="../../Specs/att.written.xml" />
            <!-- set 2: attr classes that are a member of a class that is not itself
                 a member of another attr class, and thus is listed above -->
            <xi:include href="../../Specs/att.ascribed.directed.xml" />
            <xi:include href="../../Specs/att.datable.xml" />
            <xi:include href="../../Specs/att.dimensions.xml" />
            <xi:include href="../../Specs/att.divLike.xml" />
            <xi:include href="../../Specs/att.duration.xml" />
            <xi:include href="../../Specs/att.global.xml" />
            <xi:include href="../../Specs/att.handFeatures.xml" />
            <xi:include href="../../Specs/att.media.xml" />
            <xi:include href="../../Specs/att.naming.xml" />
            <xi:include href="../../Specs/att.pointing.group.xml" />
            <xi:include href="../../Specs/att.segLike.xml" />
            <xi:include href="../../Specs/att.transcriptional.xml" />
            <!-- set 3: attr classes that are a member of a class in set 2 -->
            <xi:include href="../../Specs/att.damaged.xml" />
            <xi:include href="../../Specs/att.timed.xml" />
          </specGrp>
        </div>
      </div>
    </div>
    <div type="div2" xml:id="STECCM">
      <head>Model Classes</head>
      <p
      >As noted above, the members of a given TEI model class share the property that they can all
        appear in the same location within a document. Wherever possible, the content model of a TEI
        element is expressed not directly in terms of specific elements, but indirectly in terms of
        particular model classes. This makes content models simpler and more consistent; it also
        makes them much easier to understand and to modify.</p>
      <p
      >Like attribute classes, model classes may have subclasses or superclasses. Just as elements
        inherit from a class the ability to appear in certain locations of a document (wherever the
        class can appear), so all members of a subclass inherit the ability to appear wherever any
        superclass can appear. To some extent, the class system thus provides a way of reducing the
        whole TEI galaxy of elements into a tidy hierarchy. This is however not entirely the
        case.</p>
      <p
      >In fact, the nature of a given class of elements can be considered along two dimensions: as
        noted, it defines a set of places where the class members are permitted within the document
        hierarchy; it also implies a semantic grouping of some kind. For example, the very large
        class of elements which can appear within a paragraph comprises a number of other classes,
        all of which have the same structural property, but which differ in their field of
        application. Some are related to highlighting, while others relate to names or places, and
        so on. In some cases, the <soCalled
        >set of places where class members are
          permitted</soCalled> is very constrained: it may just be within one specific element, or
        one class of element, for example. In other cases, elements may be permitted to appear in
        very many places, or in more than one such set of places.</p>
      <p
      >These factors are reflected in the way that model classes are named. If a model class has a
        name containing <val>part</val>, such as <ident
          type="class"
        >model.divPart</ident> or <ident
          type="class"
        >model.biblPart</ident> then it is primarily defined in terms of its
        structural location. For example, those elements (or classes of element) which appear as
        content of a <gi>div</gi> constitute the <ident
          type="class"
        >model.divPart</ident> class;
        those which appear as content of a <gi>bibl</gi> constitute the <ident
          type="class"
        >model.biblPart</ident> class. If, however, a model class has a name containing
          <val>like</val>, such as <ident
          type="class"
        >model.biblLike</ident> or <ident
          type="class"
        >model.nameLike</ident>, the implication is that its members all have some additional
        semantic property in common, for example containing a bibliographic description, or
        containing some form of name, respectively. These semantically-motivated classes often
        provide a useful way of dividing up large structurally-motivated classes: for example, the
        very general structural class <ident
          type="class"
        >model.pPart.data</ident> (<soCalled>data
          elements that form part of a paragraph</soCalled>) has four semantically-motivated member
        classes (<ident type="class">model.addressLike</ident>, <ident
          type="class"
        >model.dateLike</ident>, <ident
          type="class"
        >model.measureLike</ident>, and <ident
          type="class"
        >model.nameLike</ident>), the last of these being itself a superclass with
        several members.</p>
      <p>Although most classes are defined by the <ident
          type="module"
        >tei</ident> infrastructure
        module, a class cannot be populated unless some other specific module is included in a
        schema, since element declarations are contained by modules. Classes are not declared
          <soCalled
        >top down</soCalled>, but instead gain their members as a consequence of
        individual elements' declaration of their membership. The same class may therefore contain
        different members, depending on which modules are active. Consequently, the content model of
        a given element (being expressed in terms of model classes) may differ depending on which
        modules are active. </p>
      <p
      >Some classes contain only a single member, even when all modules are loaded. One reason for
        declaring such a class is to make it easier for a customization to add new member elements
        in a specific place, particularly in areas where the TEI does not make fully elaborated
        proposals. For example, the TEI class <ident
          type="class"
        >model.rdgLike</ident>, initially
        empty, is expanded by the <ident
          type="module"
        >textcrit</ident> module to include just the
        TEI <gi
        >rdg</gi> element. A project wishing to add an alternative way of structuring
        text-critical information could do so by defining their own elements and adding it to this
        class.</p>
      <p
      >Another reason for declaring single-member classes is where the class members are not
        needed in all documents, but appear in the same place as elements which are very frequently
        required. For example, the specialized element <gi
        >g</gi> used to represent a non-Unicode
        character or glyph is provided as the only member of the <ident
          type="class"
        >model.gLike</ident> class when the <ident
          type="module"
        >gaiji</ident> module is added to
        a schema. References to this class are included in almost every content model, since if it
        is used at all the <gi
        >g</gi> must be available wherever text is available; however these
        references have no effect unless the gaiji module is loaded.</p>
      <p
      >At the other end of the scale, a few of the classes predefined by the tei module are
        subsequently populated with very many members. For example, the class <ident
          type="class"
        >model.pPart.edit</ident> groups all the classes of element for simple editorial
        correction and transcription which can appear within a <gi
        >p</gi> or paragraph element. The
          <ident
          type="module"
        >core</ident> module alone adds more than fifty elements to this
        class; the <ident
          type="module"
        >namesdates</ident> module adds another twenty, as does the
          <ident type="module">tagdocs</ident> module. Since the <gi
        >p</gi> element is one of the
        basic building blocks of a TEI document it is not surprising that each module will need to
        add elements to it. The class system here provides a very convenient way of controlling the
        resulting complexity. Typically, elements are not added directly to these very general
        classes, but via some intermediate semantically-motivated class. </p>
      <p
      >Just as there are a few classes which have a single member, so there are some classes which
        are used only once in the TEI architecture. These classes, which have no superclass and
        therefore do not fit into the class hierarchy defined here, are a convenient way of
        maintaining elements which are highly structured internally, but which appear from the
        outside to be uniform objects like others at the same level.<note
          place="bottom"
        >In former
          editions of these Guidelines, such elements were known metaphorically as
            <soCalled
          >crystals</soCalled>.</note> Members of such classes can only ever appear
        within one element, or one class of elements. For example, the class <ident
          type="class"
        >model.addrPart</ident> is used only to express the content model for the element
          <gi
        >address</gi>; it references some other classes of elements, which can appear
        elsewhere, and also some elements which can only appear inside an address.</p>
      <div xml:id="STBTC">
        <head>Informal Element Classifications </head>
        <p
        >Most TEI elements may also be informally classified as belonging to one of the following
          groupings: <list type="gloss">
            <label><term>divisions</term></label>
            <item
            >high level, possibly self-nesting, major divisions of texts. These elements
              populate such classes as <ident
                type="class"
              >model.divLike</ident> or <ident
                type="class"
              >model.div1Like</ident>, and typically form the largest component units
              of a text. </item>
            <label><term>chunks</term>
            </label>
            <item
            >elements such as paragraphs and other paragraph-level elements, which can appear
              directly within texts or within divisions of them, but not (usually) within other
              chunks. These elements populate the class <ident
                type="class"
              >model.divPart</ident>,
              either directly or by means of other classes such as <ident
                type="class"
              >model.pLike</ident> (paragraph-like elements), <ident
                type="class"
              >model.entryLike</ident>, etc.</item>
            <label><term>phrase-level elements</term>
            </label>
            <item
            >elements such as highlighted phrases, book titles, or editorial corrections which
              can occur only within chunks, but not between them (and thus cannot appear directly
              within a division). These elements populate the class <ident
                type="class"
              >model.phrase</ident>.<note
                place="bottom"
              >Note that in this context,
                  <term
                >phrase</term> means any string of characters, and can apply to individual
                words, parts of words, and groups of words indifferently; it does not refer only to
                linguistically-motivated phrasal units. This may cause confusion for readers
                accustomed to applying the word in a more restrictive sense.</note></item>
          </list>
        </p>
        <p
        >The TEI also identifies two further groupings derived from these three: <list
            type="gloss"
          >
            <label><term>inter-level elements</term></label>
            <item
            >elements such as lists, notes, quotations, etc. which can appear either between
              chunks (as children of a <gi
              >div</gi>) or within them; these elements populate the
              class <ident
                type="class"
              >model.inter</ident>. Note that this class is not a superset
              of the <ident type="class">model.phrase</ident> and <ident
                type="class"
              >model.divPart</ident> classes but rather a distinct grouping of elements which are
              both chunk-like and phrase-like. However, the classes <ident
                type="class"
              >model.phrase</ident>, <ident
                type="class"
              >model.pLike</ident>, and <ident
                type="class"
              >model.inter</ident> are all disjoint.</item>
            <label><term>components</term>
            </label>
            <item
            >elements which can appear directly within texts or text divisions; this is a
              combination of the inter- and chunk- level elements defined above. These elements
              populate the class <ident
                type="class"
              >model.common</ident>, which is defined as a
              superset of the classes <ident
                type="class"
              >model.divPart</ident>, <ident
                type="class"
              >model.inter</ident>, and (when the dictionary module is included in a schema)
                <ident type="class">model.entryLike</ident>.</item>
          </list> Broadly speaking, the front, body, and back of a text each comprises a series of
          components, optionally grouped into divisions. </p>
        <p
        >As noted above, some elements do not belong to any model class, and some model classes
          are not readily associated with any of the above informal groupings. However, over
          two-thirds of the <?insert totalElements?> elements defined in the present edition of
          these Guidelines are classified in this way, and future editions of these recommendations
          will extend and develop this classification scheme.</p>
        <p>A complete alphabetical list of all model classes is provided in <ptr
            target="#REF-CLASSES-MODEL"
          />.</p>
        <!-- all model class declarations: nb order is critical -->
        <!-- inline things -->
        <xi:include href="../../Specs/model.nameLike.agent.xml" />
        <xi:include href="../../Specs/model.segLike.xml" />
        <xi:include href="../../Specs/model.hiLike.xml" />
        <xi:include href="../../Specs/model.emphLike.xml" />
        <xi:include href="../../Specs/model.highlighted.xml" />
        <xi:include href="../../Specs/model.dateLike.xml" />
        <xi:include href="../../Specs/model.dimLike.xml" />
        <xi:include href="../../Specs/model.measureLike.xml" />
        <xi:include href="../../Specs/model.egLike.xml" />
        <xi:include href="../../Specs/model.graphicLike.xml" />
        <xi:include href="../../Specs/model.offsetLike.xml" />
        <xi:include href="../../Specs/model.pPart.msdesc.xml" />
        <xi:include href="../../Specs/model.pPart.editorial.xml" />
        <xi:include href="../../Specs/model.pPart.transcriptional.xml" />
        <xi:include href="../../Specs/model.pPart.edit.xml" />
        <xi:include href="../../Specs/model.linePart.xml" />
        <xi:include href="../../Specs/model.ptrLike.xml" />
        <xi:include href="../../Specs/model.lPart.xml" />
        <xi:include href="../../Specs/model.global.meta.xml" />
        <xi:include href="../../Specs/model.milestoneLike.xml" />
        <xi:include href="../../Specs/model.gLike.xml" />
        <xi:include href="../../Specs/model.oddDecl.xml" />
        <xi:include href="../../Specs/model.oddRef.xml" />
        <xi:include href="../../Specs/model.phrase.xml.xml" />
        <xi:include href="../../Specs/model.specDescLike.xml" />
        <!-- inter level -->
        <xi:include href="../../Specs/model.biblLike.xml" />
        <xi:include href="../../Specs/model.headLike.xml" />
        <xi:include href="../../Specs/model.labelLike.xml" />
        <xi:include href="../../Specs/model.listLike.xml" />
        <xi:include href="../../Specs/model.noteLike.xml" />
        <xi:include href="../../Specs/model.lLike.xml" />
        <xi:include href="../../Specs/model.pLike.xml" />
        <!-- used by model.divPart -->
        <xi:include href="../../Specs/model.stageLike.xml" />
        <xi:include href="../../Specs/model.featureVal.complex.xml" />
        <xi:include href="../../Specs/model.featureVal.single.xml" />
        <xi:include href="../../Specs/model.entryPart.xml" />
        <xi:include href="../../Specs/model.entryPart.top.xml" />
        <xi:include href="../../Specs/model.eventLike.xml" />
        <xi:include href="../../Specs/model.global.edit.xml" />
        <xi:include href="../../Specs/model.global.spoken.xml" />
        <xi:include href="../../Specs/model.divPart.xml" />
        <xi:include href="../../Specs/model.persStateLike.xml" />
        <xi:include href="../../Specs/model.personLike.xml" />
        <xi:include href="../../Specs/model.personPart.xml" />
        <xi:include href="../../Specs/model.placeNamePart.xml" />
        <xi:include href="../../Specs/model.placeStateLike.xml" />
        <xi:include href="../../Specs/model.orgPart.xml" />
        <xi:include href="../../Specs/model.publicationStmtPart.agency.xml" />
        <xi:include href="../../Specs/model.publicationStmtPart.detail.xml" />
        <xi:include href="../../Specs/model.availabilityPart.xml" />
        <xi:include href="../../Specs/model.certLike.xml" />
        <xi:include href="../../Specs/model.descLike.xml" />
        <xi:include href="../../Specs/model.identEquiv.xml" />
        <xi:include href="../../Specs/model.identSynonyms.xml" />
        <xi:include href="../../Specs/model.quoteLike.xml" />
        <xi:include href="../../Specs/model.attributable.xml" />
        <xi:include href="../../Specs/model.rdgLike.xml" />
        <xi:include href="../../Specs/model.respLike.xml" />
        <xi:include href="../../Specs/model.divWrapper.xml" />
        <xi:include href="../../Specs/model.divTopPart.xml" />
        <xi:include href="../../Specs/model.divTop.xml" />
        <xi:include href="../../Specs/model.frontPart.drama.xml" />
        <xi:include href="../../Specs/model.pLike.front.xml" />
        <xi:include href="../../Specs/model.divBottomPart.xml" />
        <xi:include href="../../Specs/model.divBottom.xml" />
        <xi:include href="../../Specs/model.titlepagePart.xml" />
        <xi:include href="../../Specs/model.msQuoteLike.xml" />
        <xi:include href="../../Specs/model.msItemPart.xml" />
        <xi:include href="../../Specs/model.choicePart.xml" />
        <xi:include href="../../Specs/model.recordingPart.xml" />
        <!-- in TS-->
        <xi:include href="../../Specs/model.imprintPart.xml" />
        <xi:include href="../../Specs/model.catDescPart.xml" />
        <xi:include href="../../Specs/model.settingPart.xml" />
        <xi:include href="../../Specs/model.textDescPart.xml" />
        <xi:include href="../../Specs/model.castItemPart.xml" />
        <xi:include href="../../Specs/model.physDescPart.xml" />
        <xi:include href="../../Specs/model.addressLike.xml" />
        <xi:include href="../../Specs/model.nameLike.xml" />
        <xi:include href="../../Specs/model.persNamePart.xml" />
        <!-- from ND -->
        <xi:include href="../../Specs/model.global.xml" />
        <xi:include href="../../Specs/model.featureVal.xml" />
        <xi:include href="../../Specs/model.biblPart.xml" />
        <xi:include href="../../Specs/model.frontPart.xml" />
        <!-- These classes refer only to level 1 or to primitive lowlevel classes or to elements -->
        <xi:include href="../../Specs/model.addrPart.xml" />
        <xi:include href="../../Specs/model.pPart.data.xml" />
        <xi:include href="../../Specs/model.inter.xml" />
        <xi:include href="../../Specs/model.cmc.xml" />
        <xi:include href="../../Specs/model.common.xml" />
        <!-- needs model.inter -->
        <xi:include href="../../Specs/model.phrase.xml" />
        <!-- needs model.phrase -->
        <xi:include href="../../Specs/model.paraPart.xml" />
        <xi:include href="../../Specs/model.limitedPhrase.xml" />
        <xi:include href="../../Specs/model.divLike.xml" />
        <xi:include href="../../Specs/model.divGenLike.xml" />
        <xi:include href="../../Specs/model.div1Like.xml" />
        <xi:include href="../../Specs/model.div2Like.xml" />
        <xi:include href="../../Specs/model.div3Like.xml" />
        <xi:include href="../../Specs/model.div4Like.xml" />
        <xi:include href="../../Specs/model.div5Like.xml" />
        <xi:include href="../../Specs/model.div6Like.xml" />
        <xi:include href="../../Specs/model.div7Like.xml" />
        <!-- remainder are left overs -->
        <xi:include href="../../Specs/model.annotationLike.xml" />
        <xi:include href="../../Specs/model.annotationPart.body.xml" />
        <xi:include href="../../Specs/model.applicationLike.xml" />
        <xi:include href="../../Specs/model.teiHeaderPart.xml" />
        <xi:include href="../../Specs/model.sourceDescPart.xml" />
        <xi:include href="../../Specs/model.encodingDescPart.xml" />
        <xi:include href="../../Specs/model.editorialDeclPart.xml" />
        <xi:include href="../../Specs/model.profileDescPart.xml" />
        <xi:include href="../../Specs/model.standOffPart.xml" />
      </div>
    </div>
  </div>
  <div type="div2" xml:id="STmacros">
    <head>Macros</head>
    <p
    >The infrastructure module defined by this chapter also declares a number of
        <term
      >macros</term>, or shortcut names for frequently occurring parts of other declarations.
      Macros are used in two ways in the TEI scheme: to stand for frequently-encountered content
      models, or parts of content models (<ptr
        target="#STECST"
      />); and to stand for attribute
      datatypes (<ptr target="#DTYPES" />).<!--Macros are implemented
as patterns in the RELAX NG schema fragments, and as parameter
entities in the XML DTD fragments.--></p>
    <div type="div3" xml:id="STECST">
      <head>Standard Content Models</head>
      <p
      >As far as possible, the TEI schemas use the following set of frequently-encountered content
        models to help achieve consistency among different elements. <specList>
          <specDesc key="macro.paraContent" />
          <specDesc key="macro.limitedContent" />
          <specDesc key="macro.phraseSeq" />
          <specDesc key="macro.phraseSeq.limited" />
          <specDesc key="macro.specialPara" />
          <specDesc key="macro.xtext" />
        </specList>
      </p>
      <!-- MDH 2013-04-25: Processing instructions to insert content per 
      https://sourceforge.net/p/tei/bugs/512/. -->
<!--    NOTE: These "insert" processing instructions are processed in P5/Utilities/expand.xsl.  -->
      <p
      >The present version of the TEI Guidelines includes some <?insert totalElements?> different
        elements. <ptr
          target="#tab-content-models"
        /> shows, in descending order of frequency, the
        seven most commonly used content models.<?insert tab-content-models?></p>
      <specGrp>
        <xi:include href="../../Specs/macro.abContent.xml" />
        <xi:include href="../../Specs/macro.paraContent.xml" />
        <xi:include href="../../Specs/macro.limitedContent.xml" />
        <xi:include href="../../Specs/macro.phraseSeq.xml" />
        <xi:include href="../../Specs/macro.phraseSeq.limited.xml" />
        <xi:include href="../../Specs/macro.specialPara.xml" />
        <xi:include href="../../Specs/macro.xtext.xml" />
      </specGrp>
    </div>
    <div type="div3" xml:id="DTYPES">
      <head>Datatype Specifications</head>
      <p
      >The values which attributes may take in a TEI schema are defined, for the most part, by
        reference to a TEI <term
        >datatype specification</term>. Each such specification is defined
        in terms of other primitive datatypes, derived mostly from <ref
          target="#XSD2"
        >W3C Schema
          Datatypes</ref>, literal values, or other datatypes. This indirection makes it possible
        for a TEI application to set constraints either globally or in individual cases, by
        redefining the datatype definition or the reference to it respectively. In some cases, the
        TEI datatype includes additional usage constraints which cannot be enforced by existing
        schema languages, although a TEI-compliant processor should attempt to validate them (see
        further discussion in chapter <ptr target="#CF" />).</p>
      <p>The following element is used to define a TEI datatype: <specList>
          <specDesc key="dataSpec" />
        </specList>
      </p>
      <p
      >TEI-defined datatypes may be grouped into those which define normalized values for numeric
        quantities, probabilities, or temporal expressions, those which define various kinds of
        shorthand codes or keys, and those which define pointers or links.</p>
      <p
      >The following datatypes are used for attributes which are intended to hold normalized
        values of various kinds. First, expressions of quantity or probability: <specList
        >
          <specDesc key="teidata.certainty" />
          <specDesc key="teidata.probability" />
          <specDesc key="teidata.numeric" />
          <specDesc key="teidata.interval" />
          <specDesc key="teidata.count" />
        </specList>
      </p>
      <p>Examples of attributes using the <ident
          type="datatype"
        >teidata.probability</ident>
        datatype include <att>degree</att> on <gi>damage</gi> or <gi
        >certainty</gi>; examples of
          <ident type="datatype">teidata.numeric</ident> include <att
        >quantity</att> on members of
        the <ident type="class">att.measurement</ident> class or <att
        >value</att> on
          <gi>numeric</gi>; examples of <ident
          type="datatype"
        >teidata.count</ident> include
          <att>cols</att> on <gi>cell</gi> and <gi>table</gi>.</p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-1"
        n="Numeric Datatypes"
      >
        <xi:include href="../../Specs/teidata.certainty.xml" />
        <xi:include href="../../Specs/teidata.probability.xml" />
        <xi:include href="../../Specs/teidata.numeric.xml" />
        <xi:include href="../../Specs/teidata.interval.xml" />
        <xi:include href="../../Specs/teidata.count.xml" />
      </specGrp>
      <p
      >Next, the datatypes used for attributes which are intended to hold normalized dates or
        times, durations, truth values, and language identifiers: <specList>
          <specDesc key="teidata.duration.w3c" />
          <!-- see ND <specDesc key="teidata.duration.iso"/> -->
          <specDesc key="teidata.temporal.w3c" />
          <!-- temporary working placement -->
          <specDesc key="teidata.temporal.working" />
          <!-- see ND <specDesc key="teidata.temporal.iso"/> -->
          <specDesc key="teidata.truthValue" />
          <specDesc key="teidata.xTruthValue" />
          <specDesc key="teidata.language" />
        </specList>
      </p>
      <p>Note that in each of these cases the values used are those
      recommended by existing international standards: ISO 8601 as
      profiled by <ref target="#XSD2">XML Schema Part 2: Datatypes
      Second Edition</ref> in the case of durations, times, and
      date; W3C Schema datatypes in the case of truth values; and BCP
      47 in the case of language<!--; and ISO 5218 in the case of
      sex-->.</p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-2"
        n="Normalized Datatypes"
      >
        <xi:include href="../../Specs/teidata.temporal.w3c.xml" />
        <xi:include href="../../Specs/teidata.temporal.working.xml" />
        <!-- included in ND <xi:include href="../../Specs/teidata.duration.iso.xml"/> -->
        <!-- included in ND <xi:include href="../../Specs/teidata.temporal.iso.xml"/> -->
        <xi:include href="../../Specs/teidata.duration.w3c.xml" />
        <xi:include href="../../Specs/teidata.truthValue.xml" />
        <xi:include href="../../Specs/teidata.xTruthValue.xml" />
        <xi:include href="../../Specs/teidata.language.xml" />
      </specGrp>
      <p>The following datatypes have more specialized uses: <specList>
          <specDesc key="teidata.namespace" />
          <specDesc key="teidata.namespaceOrName" />
          <specDesc key="teidata.outputMeasurement" />
          <specDesc key="teidata.pattern" />
          <specDesc key="teidata.point" />
          <specDesc key="teidata.pointer" />
          <specDesc key="teidata.authority" />
          <specDesc key="teidata.version" />
          <specDesc key="teidata.versionNumber" />
          <specDesc key="teidata.replacement" />
          <specDesc key="teidata.xpath" />
        </specList>
      </p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-3"
        n="Notation and pointer datatypes"
      >
        <xi:include href="../../Specs/teidata.namespace.xml" />
        <xi:include href="../../Specs/teidata.namespaceOrName.xml" />
        <xi:include href="../../Specs/teidata.outputMeasurement.xml" />
        <xi:include href="../../Specs/teidata.pattern.xml" />
        <xi:include href="../../Specs/teidata.point.xml" />
        <xi:include href="../../Specs/teidata.pointer.xml" />
        <xi:include href="../../Specs/teidata.authority.xml" />
        <xi:include href="../../Specs/teidata.version.xml" />
        <xi:include href="../../Specs/teidata.versionNumber.xml" />
        <xi:include href="../../Specs/teidata.replacement.xml" />
        <xi:include href="../../Specs/teidata.xpath.xml" />
      </specGrp>
      <p
      >By far the largest number of TEI attributes take values which are coded values or names of
        some kind. These values may be constrained or defined in a number of different ways, each of
        which is given a different name, as follows: <specList>
          <specDesc key="teidata.word" />
          <specDesc key="teidata.text" />
          <specDesc key="teidata.name" />
          <specDesc key="teidata.enumerated" />
          <specDesc key="teidata.gender" />
          <specDesc key="teidata.sex" />
          <specDesc key="teidata.xmlName" />
          <specDesc key="teidata.prefix" />
        </specList>
      </p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.word</ident>, such as <att>age</att> on
          <gi
        >person</gi>, are used to supply an identifier expressed as any kind of single token or
        word. The TEI places a few constraints on the characters which may be used for this purpose:
        only Unicode characters classified as letters, digits, punctuation characters, or symbols
        can appear in an attribute value of this kind. Note in particular that such values cannot
        include whitespace characters. Legal values include <val
        >cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e_content</val>, or <val
        >xml:id</val>, but not <val>grand
          wazoo</val>. Attributes of this kind are sometimes used to associate (by co-reference)
        elements of different types.</p>
      <p
      >Where identifiers are defined externally, for example as part of a database or file system,
        the inability to include whitespace or other special characters in a value may be
        problematic. In other cases, it may also be simply more convenient to supply a short
        sequence of natural language words including spaces as a single value. For these reasons, we
        also provide a datatype <ident
        >teidata.text</ident> which does permit whitespace and indeed
        any other Unicode character. Legal values include <val
        >cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e-content</val>, <val>xml:id</val>, and <val
        >grand wazoo</val>. This
        datatype should be used with care since XML will not normalize whitespace characters within
        it: for example the values <code>n="a  b"</code> (two spaces) and <code
        >n="a   b"</code> (three
        spaces) would be considered distinct. This case should be distinguished from that of an
        attribute permitting multiple values, each of which may be separated by whitespace which
          <emph>will</emph> be normalized (see further <ptr
          target="#TD-datatypes"
        />). </p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.name</ident> are similar to those of type
          <ident
          type="datatype"
        >teidata.word</ident>, but with the additional constraint that they
        must be legal XML identifiers, as defined by the XML 1.0 specification, or successors.
        Hence, they may not begin with digits or punctuation characters. Legal identifiers include
          <val>cholmondeley</val>, <val>été</val>, <val>e_content</val>, or <val
        >xml:id</val>, but
        not <val>grand wazoo</val> or <val
        >1234</val>. Attributes of this kind are typically used to
      represent XML element or attribute names.</p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.xmlName</ident> are similar to those of
      type <ident type="datatype">teidata.name</ident>, but with the
      additional constraint that they must not contain a colon
      character (<mentioned>:</mentioned>, U+003A). Thus attributes of
      this kind are used to represent XML element or attribute names
      that do not have a namespace prefix.</p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.prefix</ident>, such as <att>ident</att>
      of <gi>prefixDef</gi>, are restricted to strings that form legal
      URI prefixes.<note place="bottom">Technically <ref
            target="https://tools.ietf.org/html/rfc3986#section-3.1"
          >the
      specification</ref> permits the 26 uppercase letters
      <mentioned>A-Z</mentioned>; however, since <quote>the canonical
      form is lowercase and documents that specify schemes must do so
      with lowercase letters</quote>, the TEI <ident
            type="datatype"
          >teidata.prefix</ident> datatype does not permit
      uppercase letters.</note> Examples of valid values are
      <val>http</val>, <val>https</val>, <val>tn3270</val>,
      <val>xmlrpc.beep</val>, and <val>view-source</val>.</p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.enumerated</ident>, such as
          <att>new</att> on <gi>shift</gi> or <att
        >evidence</att> supplied by <ident
          type="class"
        >att.editLike</ident>, have the same definition as <ident
          type="datatype"
        >teidata.word</ident> above, with the added constraint that the word supplied is taken
        from a specific list of possibilities. In each case, the element or class specification
        which includes the definition for the attribute will also contain a list of possible values,
        together with a prose description of their intended significance. This list may be open (in
        which case the list is advisory), or closed (in which case it determines the range of legal
        values). In this latter case, the datatype will not be <ident
          type="datatype"
        >teidata.enumerated</ident>, but an explicit list of the possible values.</p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-4"
        n="Coded value datatypes"
      >
        <xi:include href="../../Specs/teidata.word.xml" />        
        <xi:include href="../../Specs/teidata.text.xml" />
        <xi:include href="../../Specs/teidata.name.xml" />
        <xi:include href="../../Specs/teidata.xmlName.xml" />
        <xi:include href="../../Specs/teidata.prefix.xml" />
        <xi:include href="../../Specs/teidata.enumerated.xml" />
        <xi:include href="../../Specs/teidata.gender.xml" />
        <xi:include href="../../Specs/teidata.sex.xml" />
      </specGrp>
      <p
      >An attribute may, of course, take more than one value of a given type, for example a list
        of pointer values, or a list of words. In the TEI scheme, this information is regarded as a
        property of the <gi
        >datatype</gi> element used to document the attribute in question rather
        than as a distinct <soCalled>datatype</soCalled>, and is provided by the
          <att>minOccurs</att> or <att
        >maxOccurs</att> attribute. See further <ptr
          target="#TD-datatypes"
        />.</p>
      <p
      >In a small number of cases, an attribute may take a value of either one datatype or
        another. These cases are considered as distinct datatypes: <specList>
          <specDesc key="teidata.probCert" />
          <specDesc key="teidata.unboundedCount" />
          <specDesc key="teidata.nullOrName" />
        </specList>
      </p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-5"
        n="Complex datatypes"
      >
        <xi:include href="../../Specs/teidata.probCert.xml" />
        <xi:include href="../../Specs/teidata.unboundedCount.xml" />
        <xi:include href="../../Specs/teidata.nullOrName.xml" />
      </specGrp>
    </div>
  </div>
  <div type="div2" xml:id="STOV">
    <head>The TEI Infrastructure Module</head>
    <p>The <ident
        type="module"
      >tei</ident> module defined by this chapter is a required component
      of any TEI schema. It provides declarations for all datatypes, and initial declarations for
      the attribute classes, model classes, and macros used by other modules in the TEI scheme. Its
      components are listed below in alphabetical order:
      <moduleSpec xml:id="DSTTEI2" ident="tei" type="core">
        <idno type="FPI">TEI Infrastructure</idno>
        <desc
          xml:lang="en"
          versionDate="2018-07-12"
        >Declarations for classes, datatypes, and macros available to all TEI modules</desc>
        <desc
          xml:lang="fr"
          versionDate="2018-07-09"
        >Infrastructure de la TEI</desc>
        <desc
          xml:lang="zh-TW"
          versionDate="2018-07-09"
        >所有TEI模組可用的元素集、資料類型、巨集指令之宣告</desc>
        <desc
          xml:lang="it"
          versionDate="2018-07-09"
        >Dichiarazione di classi, tipi di dati (datatype)e macro disponibili in tutti i moduli TEI</desc>
        <desc
          xml:lang="pt"
          versionDate="2018-07-09"
        >Declaraçoes de classes, tipos de dados, e macros disponíveis em todos os módulos TEI </desc>
        <desc
          xml:lang="ja"
          versionDate="2018-07-09"
        >全TEIモジュールで使用可能なデータ型，クラス，マクロ。</desc>
      </moduleSpec>
    </p>
    <p
    >The order in which declarations are made within the infrastructure module is critical, since
      several class declarations refer to others, which must therefore precede them. Other
      constraints on the order of declarations derive from the way in which the modularity of the
      TEI scheme is implemented in different schema languages. The XML DTD fragment implementing
      this TEI module makes extensive use of <term
      >parameter entities</term> and <term>marked
        sections</term> to effect a kind of conditional construction; the RELAX NG schema fragment
      similarly predeclares a number of patterns with null (<soCalled
      >notAllowed</soCalled>) values.
      These issues are further discussed in chapter <ptr target="#IM" />.</p>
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
  xmlns:xi="http://www.w3.org/2001/XInclude"
  type="div1"
  xml:id="ST"
  n="3"
>
  <head>The TEI Infrastructure</head>
  <p
  >This chapter describes the infrastructure for the encoding scheme defined by these Guidelines.
    It introduces the conceptual framework within which the following chapters are to be understood,
    and the means by which that conceptual framework is implemented. It assumes some familiarity
    with XML and XML schemas (see chapter <ptr
      target="#SG"
    />) but is intended to be accessible to
    any user of these Guidelines. Other chapters supply further technical details, in particular
    chapter <ptr
      target="#TD"
    /> which describes the XML schema used to express these Guidelines
    themselves, and chapter <ptr
      target="#USE"
    /> which combines a discussion of modification and
    conformance issues with a description of the intended behaviour of an ODD processor; these
    chapters should be read by anyone intending to implement a new TEI-based system.</p>
  <p>The TEI encoding scheme consists of a number of <term
    >modules</term>, each of which declares
    particular XML elements and their attributes. Part of an element's declaration includes its
    assignment to one or more element <term
    >classes</term>. Another part defines its possible
    content and attributes with reference to these classes. This indirection gives the TEI system
    much of its strength and its flexibility. Elements may be combined more or less freely to form a
      <term
    >schema</term> appropriate to a particular set of requirements. It is also easy to add
    new elements which reference existing classes or elements to a schema, as it is to exclude some
    of the elements provided by any module included in a schema.</p>
  <p
  >In principle, a TEI schema may be constructed using any combination of modules. However,
    certain TEI modules are of particular importance, and should always be included in all but
    exceptional circumstances: the module <ident
      type="module"
    >tei</ident> described in the present
    chapter is of this kind because it defines classes, macros, and datatypes which are used by all
    other modules. The <ident
      type="module"
    >core</ident> module, defined in chapter <ptr
      target="#CO"
    /> contains declarations for elements and attributes which are likely to be needed
    in almost any kind of document, and is therefore recommended for global use. The <ident
      type="module"
    >header</ident> module defined in chapter <ptr target="#HD" /> provides
    declarations for the metadata elements and attributes constituting the TEI header, a component
    which is required for TEI conformance, while the <ident
      type="module"
    >textstructure</ident>
    module defined in chapter <ptr
      target="#DS"
    /> declares basic structural elements needed for the
    encoding of most book-like objects. Most schemas will therefore need to include these four
    modules.<!--, but are free to mix and match them
with others.--></p>
  <p
  >The specification for a TEI schema is itself a TEI document, using elements from the module
    described in chapter <ptr
      target="#TD"
    />: we refer to such a document informally as an
      <term
    >ODD</term> document, from the design goal originally formulated for the system: <q
    >One
      Document Does it all</q>. Stylesheets for maintaining and processing ODD documents are
    maintained by the TEI, and these Guidelines are also maintained as such a document. As further
    discussed in <ptr
      target="#IM"
    />, an ODD document can be processed to generate a schema
    expressed using any of the three schema languages currently in wide use: the XML DTD language,
    the ISO RELAX NG language, or the W3C Schema language, as well as to generate documentation such
    as the <title>Guidelines</title> and their associated web site.</p>
  <p
  >The bulk of this chapter describes the TEI infrastructure module itself. Although it may be
    skipped at a first reading, an understanding of the topics addressed here is essential for
    anyone planning to take full advantage of the TEI customization techniques described in chapter
      <ptr target="#MD" />.</p>
  <p
  >The chapter begins by briefly characterizing each of the modules available in the TEI scheme.
    Section <ptr
      target="#STIN"
    /> describes in general terms the method of constructing a TEI schema
    in a specific schema language such as XML DTD language, RELAX NG, or W3C Schema.</p>
  <p
  >The next and largest part of the chapter introduces the attribute and element classes used to
    define groups of elements and their characteristics (section <ptr
      target="#STEC"
    />).</p>
  <p>Finally, section <ptr target="#STmacros" /> introduces the concept of <term
    >macros</term>, which
    are used to express some commonly used content models, and lists the <term
    >datatypes</term> used
    to constrain the range of legal values for TEI attributes (section <ptr
      target="#DTYPES"
    />). </p>
  <div type="div2" xml:id="STMA">
    <head>TEI Modules</head>
    <p
    >These Guidelines define several hundred elements and attributes for marking up documents of
      any kind. Each definition has the following components: <list
        rend="simple"
      >
        <item>a prose description</item>
        <item
        >a formal declaration, expressed using a special-purpose XML vocabulary defined by
          these Guidelines in combination with elements taken from the ISO schema language RELAX
          NG</item>
        <item>usage examples</item>
      </list></p>
    <p
    >Each chapter of these Guidelines presents a group of related elements, and also defines a
      corresponding set of declarations, which we call a <term
      >module</term>. All the definitions
      are collected together in the reference sections provided as an appendix. Formal declarations
      for a given chapter are collected together within the corresponding module. For convenience,
      each element is assigned to a single module, typically for use in some specific application
      area, or to support a particular kind of usage. A module is thus simply a convenient way of
      grouping together a number of associated element declarations. In the simple case, a TEI
      schema is made by combining together a small number of modules, as further described in
      section <ptr target="#STIN" /> below.</p>
      <p
    >The following table lists the modules defined by the current release of these Guidelines: 
      <table xml:id="tab-mods">
        <!-- following table generated by P5/Utilities/generate_module_table.xsl at 2024-11-16T16:54:39-05:00 -->
        <!-- based on P5 Version 4.9.0a. Last updated on 9th November 2024, revision 28371d145 -->
        <row role="label">
          <cell>Module name</cell>
          <cell>Where defined</cell>
          <cell>Formal public identifier</cell>
        </row>
        <row>
          <cell>tei</cell>
          <cell><ptr target="#ST" /></cell>
          <cell>TEI Infrastructure</cell>
        </row>
        <row>
          <cell>header</cell>
          <cell><ptr target="#HD" /></cell>
          <cell>Common Metadata</cell>
        </row>
        <row>
          <cell>core</cell>
          <cell><ptr target="#CO" /></cell>
          <cell>Common Core</cell>
        </row>
        <row>
          <cell>textstructure</cell>
          <cell><ptr target="#DS" /></cell>
          <cell>Default Text Structure</cell>
        </row>
        <row>
          <cell>gaiji</cell>
          <cell><ptr target="#WD" /></cell>
          <cell>Character and Glyph Documentation</cell>
        </row>
        <row>
          <cell>verse</cell>
          <cell><ptr target="#VE" /></cell>
          <cell>Verse</cell>
        </row>
        <row>
          <cell>drama</cell>
          <cell><ptr target="#DR" /></cell>
          <cell>Performance Texts</cell>
        </row>
        <row>
          <cell>spoken</cell>
          <cell><ptr target="#TS" /></cell>
          <cell>Transcribed Speech</cell>
        </row>
        <row>
          <cell>cmc</cell>
          <cell><ptr target="#CMC" /></cell>
          <cell>TEI-CMC</cell>
        </row>
        <row>
          <cell>dictionaries</cell>
          <cell><ptr target="#DI" /></cell>
          <cell>Dictionaries</cell>
        </row>
        <row>
          <cell>msdescription</cell>
          <cell><ptr target="#MS" /></cell>
          <cell>Manuscript Description</cell>
        </row>
        <row>
          <cell>transcr</cell>
          <cell><ptr target="#PH" /></cell>
          <cell>Transcription of Primary Sources</cell>
        </row>
        <row>
          <cell>textcrit</cell>
          <cell><ptr target="#TC" /></cell>
          <cell>Text Criticism</cell>
        </row>
        <row>
          <cell>namesdates</cell>
          <cell><ptr target="#ND" /></cell>
          <cell>Names, dates, persons and places</cell>
        </row>
        <row>
          <cell>figures</cell>
          <cell><ptr target="#FT" /></cell>
          <cell>Tables, Formulæ, Notated Music, Figures</cell>
        </row>
        <row>
          <cell>corpus</cell>
          <cell><ptr target="#CC" /></cell>
          <cell>Metadata for Language Corpora</cell>
        </row>
        <row>
          <cell>linking</cell>
          <cell><ptr target="#SA" /></cell>
          <cell>Linking, Segmentation, and Alignment</cell>
        </row>
        <row>
          <cell>analysis</cell>
          <cell><ptr target="#AI" /></cell>
          <cell>Analysis and Interpretation</cell>
        </row>
        <row>
          <cell>iso-fs</cell>
          <cell><ptr target="#FS" /></cell>
          <cell>Feature Structures</cell>
        </row>
        <row>
          <cell>nets</cell>
          <cell><ptr target="#GD" /></cell>
          <cell>Graphs, networks, and trees</cell>
        </row>
        <row>
          <cell>certainty</cell>
          <cell><ptr target="#CE" /></cell>
          <cell>Certainty and Uncertainty</cell>
        </row>
        <row>
          <cell>tagdocs</cell>
          <cell><ptr target="#TD" /></cell>
          <cell>Documentation Elements</cell>
        </row>
      </table>
    </p>
    <p
    >For each module listed above, the corresponding chapter gives a full description of the
      classes, elements, and macros which it makes available when it is included in a schema. Other
      chapters of these Guidelines explore other aspects of using the TEI scheme.</p>
  </div>
  <div type="div2" xml:id="STIN">
    <head>Defining a TEI Schema</head>
    <p
    >To determine that an XML document is valid (as opposed to merely well-formed), its structure
      must be checked against a schema, as discussed in chapter <ptr
        target="#SG"
      />. For a valid TEI
      document, this schema must be a conformant TEI schema, as further defined in chapter <ptr
        target="#CF"
      />. Local systems may allow their schema to be implicit, but for interchange
      purposes the schema associated with a document <emph
      >must</emph> be made explicit. The method
      of doing this recommended by these Guidelines is to provide explicitly or by reference a TEI
      schema specification against which the document may be validated.</p>
    <p
    >A TEI-conformant schema is a specific combination of TEI modules, possibly also including
      additional declarations that modify the element and attribute declarations contained by each
      module, for example to suppress or rename some elements. The TEI provides an
      application-independent way of specifying a TEI schema by means of the <gi
      >schemaSpec</gi>
      element defined in chapter <ptr
        target="#TD"
      />. The same system may also be used to specify a
      schema which extends the TEI by adding new elements explicitly, or by reference to other XML
      vocabularies. In either case, the specification may be processed to generate a formal schema,
      expressed in a variety of specific schema languages, such as XML DTD language, RELAX NG, or
      W3C Schema. These output schemas can then be used by an XML processor such as a validator or
      editor to validate or otherwise process documents. Further information about the processing of
      a TEI formal specification is given in chapter <ptr target="#USE" />.</p>
    <div type="div3" xml:id="STINsimpleExample">
      <head>A Simple Customization</head>
      <p
      >The simplest customization of the TEI scheme combines just the four recommended modules
        mentioned above. In ODD format, this schema specification takes this form: <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="STINsimpleExample-egXML-tv"
          xml:lang="und"
          source="#UND"
        >
          <schemaSpec ident="TEI-minimal" start="TEI">
            <moduleRef key="tei" />
            <moduleRef key="header" />
            <moduleRef key="core" />
            <moduleRef key="textstructure" />
          </schemaSpec>
        </egXML></p>
      <p
      >This schema specification contains references to each of four modules, identified by the
          <att>key</att> attribute on the <gi
        >moduleRef</gi> element. The schema specification
        itself is also given an identifier (<ident
        >TEI-minimal</ident>). An ODD processor will
        generate an appropriate schema from this set of declarations, expressed using the XML DTD
        language, the ISO RELAX NG language, the W3C Schema language, or in principle any other
        adequately powerful schema language. The resulting schema may then be associated with the
        document instance by one of a number of different mechanisms, as further described in
        chapter <ptr
          target="#SG"
        />. The start point (or root element) of document instances to be
        validated against the schema is specified by means of the <att
        >start</att> attribute.
        Further information about the processing of an ODD specification is given in <ptr
          target="#IM"
        />. </p>
    </div>
    <div type="div3" xml:id="STINlargerExample">
      <head>A Larger Customization</head>
      <p
      >These Guidelines introduce each of the modules making up the TEI scheme one by one, and
        therefore, for clarity of exposition, each chapter focusses on elements drawn from a single
        module. In reality, of course, the markup of a text will draw on elements taken from many
        different modules, partly because texts are heterogeneous objects, and partly because
        encoders have different goals. Some examples of this heterogeneity include: <list
          rend="bulleted"
        >
          <item
          >a text may be a collection of other texts of different types: for example, an
            anthology of prose, verse, and drama;</item>
          <item
          >a text may contain other smaller, embedded texts: for example, a poem or song
            included in a prose narrative;</item>
          <item
          >some sections of a text may be written in one form, and others in a different form:
            for example, a novel where some chapters are in prose, others take the form of
            dictionary entries, and still others the form of scenes in a play; </item>
          <item
          >an encoded text may include detailed analytic annotation, for example of rhetorical
            or linguistic features; </item>
          <item
          >an encoded text may combine a literal transcription with a diplomatic edition of the
            same or different sources; </item>
          <item
          >the description of a text may require additional specialized metadata elements, for
            example when describing manuscript material in detail.</item>
        </list></p>
      <p
      >The TEI provides mechanisms to support all of these and many other use cases. The
        architecture permits elements and attributes from any combination of modules to co-exist
        within a single schema. Within particular modules, elements and attributes are provided to
        support differing views of the <soCalled
        >granularity</soCalled> of a text, for example:
          <list rend="bulleted">
          <item>a definition of a corpus or collection as a series of <gi
            >TEI</gi> documents,
            sharing a common TEI header (see chapter <ptr
              target="#CC"
            />)</item>
          <item
          >a definition of composite texts which combine optional front- and back-matter with a
            group of collected texts, themselves possibly composite (see section <ptr
              target="#DSGRP"
            />)</item>
          <item>an element for the representation of <term
            >embedded texts</term>, where one
            narrative appears to <soCalled
            >float</soCalled> within another (see section <ptr
              target="#DSFLT"
            />)</item>
        </list></p>
      <p
      >Subsequent chapters of these Guidelines describe in detail markup constructs appropriate
        for these and many other possible features of interest. The markup constructs can be
        combined as needed for any given set of applications or project.</p>
      <p
      >For example, a project aiming to produce an ambitious digital edition of a collection of
        manuscript materials, to include detailed metadata about each source, digital images of the
        content, along with a detailed transcription of each source, and a supporting biographical
        and geographical database might need a schema combining several modules, as follows: <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="STINlargerExample-egXML-kg"
          source="#UND"
        ><schemaSpec ident="TEI-PROJECT" start="TEI">
            <moduleRef key="tei" />
            <moduleRef key="header" />
            <moduleRef key="core" />
            <moduleRef key="textstructure" />
            <moduleRef key="msdescription" />
            <!-- manuscript description -->
            <moduleRef key="transcr" />
            <!-- transcription of primary sources -->
            <moduleRef key="figures" />
            <!-- figures and tables -->
            <moduleRef key="namesdates" />
            <!-- names, dates, people, and places -->
          </schemaSpec></egXML></p>
      <p
      >Alternatively, a simpler schema might be used for a part of such a project: those preparing
        the transcriptions, for example, might need only elements from the <ident
          type="module"
        >core</ident>, <ident type="module">textstructure</ident>, and <ident
          type="module"
        >transcr</ident> modules, and might therefore prefer to use a simpler schema such as that
        generated by the following: <egXML
          xmlns="http://www.tei-c.org/ns/Examples"
          xml:id="STINlargerExample-egXML-pz"
          xml:lang="und"
          source="#UND"
        ><schemaSpec ident="TEI-TRANSCR" start="TEI">
            <moduleRef key="tei" />
            <moduleRef key="core" />
            <moduleRef key="textstructure" />
            <moduleRef key="transcr" />
          </schemaSpec></egXML>
      </p>
      <p
      >The TEI architecture also supports more detailed customization beyond the simple selection
        of modules. A schema may suppress elements from a module, suppress some of their attributes,
        change their names, or even add new elements and attributes. Detailed discussion of the kind
        of modification possible in this way is provided in <ptr
          target="#MD"
        /> and conformance
        rules relating to their application are discussed in <ptr
          target="#CF"
        />. These facilities
        are available for any schema language (though some features may not be available in all
        languages). The ODD language also makes it possible to combine TEI and non-TEI modules into
        a single schema, provided that the non-TEI module is expressed using the RELAX NG schema
        language (see further <ptr target="#ST-aliens" />).</p>
    </div>
  </div>
  <div type="div2" xml:id="STEC">
    <head>The TEI Class System</head>
    <p
    >The TEI scheme distinguishes about five hundred different elements. To aid comprehension,
      modularity, and modification, the majority of these elements are formally classified in some
      way. Classes are used to express two distinct kinds of commonality among elements. The
      elements of a class may share some set of attributes, or they may appear in the same locations
      in a content model. A class is known as an <term
      >attribute class</term> if its members share
      attributes, and as a <term
      >model class</term> if its members appear in the same locations. In
      either case, an element is said to <term
      >inherit</term> properties from any classes of which
      it is a member. </p>
    <p
    >Classes (and therefore elements which are members of those classes) may also inherit
      properties from other classes. For example, supposing that class A is a member (or a
        <term
      >subclass</term>) of class B, any element which is a member of class A will inherit not
      only the properties defined by class A, but also those defined by class B. In such a
      situation, we also say that class B is a <term
      >superclass</term> of class A. The properties of
      a superclass are inherited by all members of its subclasses. </p>
    <p
    >A basic understanding of the classes into which the TEI scheme is organized is strongly
      recommended and is essential for any successful customization of the system.</p>
    <div type="div2" xml:id="STECAT">
      <head>Attribute Classes</head>
      <p
      >An attribute class groups together elements which share some set of common attributes.
        Attribute classes are given names composed of the prefix <code
        >att.</code>, often followed
        by an adjective. For example, the members of the class <ident
          type="class"
        >att.canonical</ident> have in common a <att>key</att> and a <att
        >ref</att> attribute,
        both of which are inherited from their membership in the class rather than individually
        defined for each element. These attributes are said to be defined by (or inherited from) the
          <ident
          type="class"
        >att.canonical</ident> class. If another element were to be added to
        the TEI scheme for which these attributes were considered useful, the simplest way to
        provide them would be to make the new element a member of the <ident
          type="class"
        >att.canonical</ident> class. Note also that this method ensures that the attributes in
        question are always defined in the same way, taking the same default values etc., no matter
        which element they are attached to.</p>
      <p>Some attribute classes are defined within the <ident
          type="module"
        >tei</ident>
        infrastructural module and are thus globally available. Other attribute classes are specific
        to particular modules and thus defined in other chapters. Attributes defined by such classes
        will not be available unless the module concerned is included in a schema.</p>
      <p
      >The attributes provided by an attribute class are those specified by the class itself,
        either directly, or by inheritance from another class. For example, the attribute class
          <ident
          type="class"
        >att.pointing.group</ident> provides attributes <att>domains</att> and
          <att
        >targFunc</att> to all of its members. This class is however a subclass of the <ident
          type="class"
        >att.pointing</ident> class, from which its members also inherit the
        attributes <att>target</att>, <att>targetLang</att> and <att
        >evaluate</att>. Members of the
        class <ident
          type="class"
        >att.pointing</ident> will thus have these three attributes, while
        members of the class <ident
          type="class"
        >att.pointing.group</ident> will have all five.</p>
      <p
      >Note that some modules define superclasses of an existing infrastructural class. For
        example, the global attribute class <ident
          type="class"
        >att.divLike</ident> makes attributes
          <att>org</att> and <att>sample</att> available, while the <ident
          type="class"
        >att.metrical</ident> class, which is specific to the <ident
          type="module"
        >verse</ident>
        module, provides attributes <att>met</att>, <att>real</att>, and <att
        >rhyme</att>. Because
          <ident
          type="class"
        >att.metrical</ident> is defined as a superclass of <ident
          type="class"
        >att.divLike</ident>, all five of these attributes are available to elements; the
        declaration for <ident
          type="class"
        >att.metrical</ident> adds its three attributes to the
        three already defined by <ident
          type="class"
        >att.divLike</ident> when the <ident
          type="module"
        >verse</ident> module is included in a schema. If, however, this module is
        not included in a schema, then the <ident
          type="class"
        >att.divLike</ident> class supplies
        only the two attributes first mentioned.</p>
      <p
      >Attributes specific to particular modules are documented along with the relevant module
        rather than in the present chapter. One particular attribute class, known as <ident
          type="class"
        >att.global</ident>, is common to all modules, and is therefore described in
        some detail in the next section. A full list of all attribute classes is given in <ptr
          target="#REF-CLASSES-ATTS"
        /> below. </p>
      <div type="div2" xml:id="STGA">
        <head>Global Attributes</head>
        <p
        >The following attributes are defined in the infrastructure module for every TEI element. <specList
          >
            <specDesc
              key="att.global"
              atts="xml:id n xml:lang rend style               rendition xml:base xml:space               source cert resp                "
            />
          </specList>
        </p>
        <p>Some of these attributes (specifically <att>xml:id</att>, <att
          >n</att>, <att>xml:lang</att>, 
          <att>xml:base</att> and <att
          >xml:space</att>) are provided by the <ident
            type="class"
          >att.global</ident> attribute class itself.
          The others are provided by one its subclasses <ident
            type="class"
          >att.global.rendition</ident>,
          <ident type="class">att.global.responsibility</ident>, or <ident
            type="class"
          >att.global.source</ident>.
          Their usage is discussed in the following subsections.</p><p
        >Several other globally-available
            attributes are defined by other subclasses of the <ident
            type="class"
          >att.global</ident> class. These 
          are provided by other modules, and are therefore discussed in the chapter discussing that module. 
          A brief summary table is provided in section <ptr
            target="#STGAothers"
          /> below.</p>
        <div xml:id="STGAid">
          <head>Element Identifiers and Labels</head>
          <p>The value supplied for the <att
            >xml:id</att> attribute must be a legal
              <term
            >name</term>, as defined in the World Wide Web Consortium's <ref
              target="https://www.w3.org/TR/REC-xml/"
            >XML Recommendation</ref>. This means that it
            must begin with a letter, or the underscore character (<q
            >_</q>), and contain no
            characters other than letters, digits, hyphens, underscores, full stops, and certain
            combining and extension characters.<note
              place="bottom"
            >The colon is also by default a
              valid name character; however, it has a specific purpose in XML (to indicate namespace
              prefixes), and may not therefore be used in any other way within a name.</note></p>
          <p>In XML names (and thus the values of <att
            >xml:id</att> in an XML TEI document)
            uppercase and lowercase letters are distinguished, and thus
              <mentioned>partTime</mentioned> and <mentioned
            >parttime</mentioned> are two distinctly
            different names, and could (though perhaps unwisely) be used to denote two different
            element occurrences.</p>
          <p
          >If two elements are given the same identifier, a validating XML parser will signal a
            syntax error. The following example, therefore, is <emph
            >not</emph> valid: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-pb"
              source="#STGA-eg-4"
              valid="false"
            >
&lt;p xml:id="PAGE1"&gt;&lt;q&gt;What's it going to be then, eh?&lt;/q&gt;&lt;/p&gt; 
&lt;p xml:id="PAGE1"&gt;There was me, that is Alex, and my three droogs, that is Pete,
Georgie, and Dim, ... &lt;/p&gt;</egXML>
          </p>
          <p
          >For a discussion of methods of providing unique identifiers for elements, see section
              <ptr target="#CORS2" />.</p>
          <p>The <att
            >n</att> attribute also provides an identifying name or number for an element,
            but in this case the information need not be a legal <att
            >xml:id</att> value. Its value
            may be any string of characters; typically it is a number or other similar enumerator or
            label. For example, the numbers given to the items of a numbered list may be recorded
            with the <att
            >n</att> attribute; this would make it possible to record errors in the
            numeration of the original, as in this list of chapters, transcribed from a faulty
            original in which the number 10 is used twice, and 11 is omitted: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-kz"
            ><list rend="numbered">
                <item n="1">About These Guidelines</item>
                <item n="2">A Gentle Introduction to XML</item>
                <item n="9">Verse</item>
                <item n="10">Drama</item>
                <item n="10">Spoken Materials </item>
                <item n="12">Dictionaries</item>
              </list></egXML> The <att
            >n</att> attribute may also be used to record non-unique names
            associated with elements in a text, possibly together with a unique identifier as in the
            following example: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-xf"
              source="#UND"
            ><div type="book" n="one" xml:id="TXT0101">
                <!-- ... -->
                <div type="stanza" n="xlii">
                  <!-- ... -->
                </div>
              </div></egXML>
          </p>
          <p
          >As noted above there is no requirement to record a value for either the
              <att>xml:id</att> or the <att
            >n</att> attribute. Any XML processor can identify the
            sequential position of one element within another in an XML document without any
            additional tagging. An encoding in which each line of a long poem is explicitly labelled
            with its numerical sequence such as the following <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAid-egXML-tg"
              xml:lang="und"
              source="#UND"
            ><l n="1"><!-- ... --></l>
              <l n="2"><!-- ... --></l>
              <l n="3"><!-- ... --></l>
              <!-- ... -->
              <l n="100"><!-- ... --></l>
            </egXML> is therefore probably redundant.</p>
        </div>
        <div xml:id="STGAla">
          <head>Language Indicators</head>
          <p>The <att
            >xml:lang</att> attribute indicates the natural language and writing system
            applicable to the content of a given element. If it is not specified, the value is
            inherited from that of the immediately enclosing element. As a rule, therefore, it is
            simplest to specify the base language of the text on the <gi
            >TEI</gi> element, and allow
            most elements to take the default value for <att
            >xml:lang</att>; the language of an
            element then need be explicitly specified only for elements in languages other than the
            base language. For this reason, it is recommended practice to supply a default value for
            the <att>xml:lang</att> attribute, either on the <gi
            >TEI</gi> root element, or on both
            the <gi>teiHeader</gi> and the <gi
            >text</gi> element. The latter is appropriate in the
            not uncommon case where the text element in a TEI document uses a different default
            language from that of the TEI header attached to it. Other language shifts in the source
            should be explicitly identified by use of the <att
            >xml:lang</att> attribute on an
            element at an appropriate level wherever possible. </p>
          <p
          >In the following example schematic, an English language TEI header is attached to an
            English language text: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-eq"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI xml:lang="en">
                <teiHeader>
                  <!-- ... -->
                </teiHeader>
                <text>
                  <!-- ... -->
                </text>
              </TEI></egXML>
          </p>
          <p
          >The same effect would be obtained by specifying the default language for both header
            and text: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-sr"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI>
                <teiHeader xml:lang="en">
                  <!-- ... -->
                </teiHeader>
                <text xml:lang="en">
                  <!-- ... -->
                </text>
              </TEI></egXML>
          </p>
          <p
          >The latter approach is necessary in the case where the two differ: for example, where
            an English language header is applied to a French text: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-nh"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI>
                <teiHeader xml:lang="en">
                  <!-- ... -->
                </teiHeader>
                <text xml:lang="fr">
                  <!-- ... -->
                </text>
              </TEI></egXML>
          </p>
          <p
          >The same principle applies at any hierarchic level. In the following example, the
            default language of the text is French, but one section of it is in German: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-uf"
              xml:lang="und"
              valid="feasible"
              source="#UND"
            >
              <TEI>
                <teiHeader xml:lang="en">
                  <!-- ... -->
                </teiHeader>
                <text xml:lang="fr">
                  <body>
                    <div>
                      <!-- chapter one is in French -->
                    </div>
                    <div xml:lang="de">
                      <!-- chapter two is in German -->
                    </div>
                    <div>
                      <!-- chapter three is French -->
                    </div>
                    <!-- ... -->
                  </body>
                </text>
              </TEI></egXML>
          </p>
          <p>Similarly, in the following example the <att
            >xml:lang</att> attribute on the
              <gi
            >term</gi> element allows us to record the fact that the technical terms used are
            Latin rather than English; no <att
            >xml:lang</att> attribute is needed on the <gi>q</gi>
            element, by contrast, because it is in the same language as its parent. <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-qi"
              source="#STGA-eg-10"
            ><p xml:lang="en">The
                constitution declares <q>that no bill of attainder or <term
                    xml:lang="la"
                  >ex post
                    facto</term> law shall be passed.</q> ...</p></egXML>
          </p>
          <p
          >Note that in cases where it is advisable or necessary to identify the language of the
            text that is pointed at, the (non-global) attribute <att
            >targetLang</att> should be
            used, for example in <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAla-egXML-kd"
              source="#UND"
            ><ptr
                target="../rêve_CA.xml"
                targetLang="fr"
              /></egXML> the pointer references text written in French.</p>
          <p>The values used for the <att>xml:lang</att> and <att
            >targetLang</att> attributes must
            be constructed in a particular way, using values from standard lists. See further <ptr
              target="#CHSH"
            />.</p>
          <p
          >Additional information about a particular language may be supplied in the
              <gi>language</gi> element within the header (see section <ptr
              target="#HD41"
            />).</p>
        </div>
        <div xml:id="STGAre">
          <head>Rendition Indicators</head>
          <p>The <att>rend</att>, <att>rendition</att>, and <att
            >style</att> attributes are all used
            to give information about the physical presentation of the text in the source. In the
            following example, <att
            >rend</att> is used to indicate that both the emphasized word and
            the proper name are printed in italics: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAre-egXML-ll"
              source="#STGA-eg-11"
            ><p> ... Their motives <emph rend="italics">might</emph> be pure
                and pious; but he was equally alarmed by his knowledge of the ambitious <name
                  rend="italics"
                >Bohemond</name>, and his ignorance of the Transalpine chiefs:
                ...</p></egXML> The same effect might be achieved using the <att
            >style</att>
            attribute, as follows: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAre-egXML-pn"
              source="#STGA-eg-11"
            ><p> ... Their motives <emph
                  style="font-style: italic"
                >might</emph> be pure and pious; but he was equally alarmed by his knowledge of
                the ambitious <name
                  style="font-style: italic"
                >Bohemond</name>, and his ignorance of
                the Transalpine chiefs: ...</p></egXML> If all or most <gi
            >emph</gi> and
              <gi
            >name</gi> elements are rendered in the text by italics, it will be more convenient
            to register that fact in the TEI header once and for all (using the <gi
            >rendition</gi>
            element discussed below) and specify a <att>rend</att> or <att
            >style</att> value only
            for any elements which deviate from the stated rendition. </p>
          <p>The main difference between <att>rend</att> attribute and <att
            >style</att> is that the
            value used for the former may contain one or more tokens from any vocabulary devised by
            the encoder, separated by space characters, whereas the value used for the latter must
            be a single string taken from a formally-defined style definition language such as CSS.
            The <att
            >rend</att> attribute values are sequence-indeterminate set of
            whitespace-separated tokens, whereas <att
            >style</att> values allow whitespace and
            sequence relationships as part of the formally-defined style definition language.</p>
          <p>The <gi>rendition</gi> element defined in <ptr
              target="#HD57"
            /> may be used to hold
            repeatedly-used format descriptions. A <gi
            >rendition</gi> element can then be associated
            with any element, either by default, or by means of the global <att
            >rendition</att>
            attribute. For example: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAre-egXML-xs"
            >
              <tagsDecl>
                <!-- define italic style using CSS, selecting it as default for emph and hi elements -->
                <rendition
                  xml:id="IT"
                  scheme="css"
                  selector="emph, hi"
                >font-style: italic;</rendition>
                <!-- define a serif font family, selecting it as default for the text element -->
                <rendition
                  xml:id="FontRoman"
                  scheme="css"
                  selector="text"
                >font-family: serif;</rendition>
              </tagsDecl>
              <!-- ... -->
              <text>
                <body>
                  <div>
                    <p rendition="#IT">
                      <!-- this paragraph uses the seriffed font, but is in italic-->
                    </p>
                    <p>
                      <!-- this paragraph uses the seriffed font, but is not in italic -->
                    </p>
                  </div>
                </body>
              </text>
            </egXML>
          </p>
          <p>The <att>rendition</att> attribute always points to one or more <gi
            >rendition</gi>
            elements, each of which defines some aspect of the rendering or appearance of the text
            in its original form. These details may most conveniently be described using a formal
            style definition language, such as CSS (<ptr
              target="#CSS1"
            />) or XSL-FO (<ptr
              target="#XSL11"
            />); in some other formal language developed for a specific project; or
            even informally in running prose. Although languages such as CSS and XSL-FO are
            generally used to describe document output to screen or print, they nonetheless provide
            formal and precise mechanisms for describing the appearance of source documents,
            especially print documents, but also many aspects of manuscript documents. For example,
            both CSS and XSL-FO provide mechanisms for describing typefaces, weight, and styles;
            character and line spacing; and so on.</p>
          <p>As noted above, the <att
            >style</att> attribute is provided for encoders wishing to
            describe the appearance of individual source elements using a language such as CSS
            directly rather than by reference to a <gi
            >rendition</gi> element. Its value may be any
            expression in the chosen formal style definition language. </p>
          <p
          >Formal definition languages such as CSS typically identity a series of
              <term
            >properties</term> (such as font-style or margin-left) for which
              <term
            >values</term> are specified. A sequence of such property-value pairs makes up a
            stylesheet. The TEI uses such languages simply to describe the appearance of a source
            document, rather than to control how it should be formatted. </p>
          <p
          >In the TEI scheme, it is possible to supply information about the appearance of
            elements within a source document in the following distinct ways: <list
              rend="numbered"
            >
            <item>One or more properties may be specified as the
            default for a set of elements (based on an external
            scheme, by default CSS), using <gi>rendition</gi> elements
            and their <att>selector</att> attributes;</item>
              <item
              >One or more properties may be specified for individual element occurrences,
                using the <att
                >rend</att> attribute with any convenient set of one or more
                sequence-indeterminate tokens; </item>
              <item
              >One or more properties may be specified for individual element occurrences,
                using the <att>rendition</att> attribute to point to <gi
                >rendition</gi> elements; </item>
              <item
              >One or more properties may be supplied explicitly for individual element
                occurrences, using the <att>style</att> attribute. </item>
            </list>
          </p>
          <p
          >If the same property is specified in more than one of the above ways, the one with the
            highest number in the list above is understood to be applicable. The resulting
            properties from each way are then combined to provide the full set of property-value
            pairs applicable to the given element, and (by default) to all of its children. </p>
          <p
          >For simplicity of processing, the same formal style definition should be used
            throughout; however, the architecture does permit this to be varied, by using the
              <att
            >scheme</att> attribute to indicate a different language for one or more
              <gi
            >rendition</gi> elements. Care should be taken to ensure that such values can be
            meaningfully combined. Similar considerations apply to the use of the <att
            >rend</att>
            attribute, if this is used in combination with either <att
            >rendition</att> or
              <att>style</att>. </p>
          <p
          >Note that these TEI attributes always describe the rendition or appearance of the
            source document, <emph
            >not</emph> intended output renditions, although often the two may
            be closely related. </p>
        </div>
        
     
        <div xml:id="STGAso">
          <head>Sources, certainty, and responsibility</head>
          <p>The <att
            >source</att> attribute is used to indicate the source of an element and its content, for example 
            by pointing to a bibliographic citation for a quotation to indicate the source from which it derives.  The target of the
            pointer may be an entry in a bibliographic list of some kind, or a pointer to a digital version of the source itself. </p>

            <p>As with other TEI pointers, the value of this attribute
            is expressed as any form of URI, for example an absolute
            URL, a relative URL, or a private scheme URI that is
            expanded to a relative or absolute URL as documented in a
            <gi>prefixDef</gi>. In the following typical example a
            relative <soCalled>bare name</soCalled> URL value is used
            to point to a <gi>bibl</gi> elsewhere in the bibliography
            of the document which contains a bibliographic source for
            the quotation itself:
              <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-yt"
            >
                <p>
                  <!-- ... -->
                  <quote source="#chicago-15_ed">Grammatical theories 
                    are in flux, and the more we learn, the less we 
                    seem to know.</quote>
                  <!-- ... -->
                </p>
                <!-- ... -->
                <bibl xml:id="chicago-15_ed"><title
                  level="m"
                >The Chicago Manual of Style</title>, 
                  <edition>15th edition</edition>. 
                  <pubPlace>Chicago</pubPlace>: 
                  <publisher>University of Chicago Press</publisher> 
                  (<date>2003</date>), 
                  <biblScope unit="page">p.147</biblScope>.
                </bibl>
              </egXML></p><p>
                Alternatively, the quotation might be directly linked to the online edition of this source using a full URI :            
                <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-vc"
            >
                  <p>
                    <!-- ... -->
                    <quote
                  source="http://www.chicagomanualofstyle.org/15/ch05/ch05_sec002.html"
                >Grammatical theories 
                      are in flux, and the more we learn, the less we 
                      seem to know.</quote>
                    <!-- ... -->
                  </p> </egXML>
              <!-- sadly there's a paywall here but the URI is valid -->
              </p>
          <p>The <att>source</att> attribute is
            also used on schema documentation elements such as <gi
            >schemaSpec</gi> or <gi>elementRef</gi> to indicate
            the location from which declarations for the components being defined may 
            be obtained by an ODD processor. For example, a customization wishing to include the <gi
            >p</gi> element specifically as it was in version 2.0.1 of TEI P5 would indicate the source for this on an <gi
            >elementRef</gi> element like
            the following:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-qw"
              source="#UND"
            >
              <elementRef key="p" source="tei:2.0.1" />
            </egXML>
            Here the value of the <att
            >source</att> attribute is provided using  
            private URI syntax, using a short cut predefined for the TEI Guidelines. More generally, an ODD customization can
            point to a URI from which a compiled version of any ODD can be downloaded. The above shortcut is equivalent to
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-bt"
              source="#UND"
            >
              <elementRef
                key="p"
                source="http://www.tei-c.org/Vault/P5/2.0.1/xml/tei/odd/p5subset.xml"
              />
            </egXML>  
            Elements such as <gi>moduleRef</gi> or <gi
            >elementRef</gi> can use the <att
            >source</att> attribute in this way to
            point to any previously compiled  set of TEI ODD specifications which are to be included in a schema,  as further 
            discussed in section <ptr target="#TDbuild" />       </p>
          
          <p>The <att
            >cert</att> attribute provides a method of indicating the encoder's certainty 
           concerning an intervention or interpretation represented by the markup. It is typically used where
           the encoder wishes to supply one or more possible corrections to a text, indicating the
           certainty they wish to attach to each, as in the following example:
       
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-zx"
              source="#pythonBrian"
            >
              Blessed are the <choice><sic>cheesemakers</sic><corr
                  cert="high"
                >peacemakers</corr><corr
                  cert="low"
                >placemakers</corr></choice>: 
for they shall be called the children of God.</egXML>
          The <att
            >cert</att> attribute will usually, as here, characterize the degree of certainty simply as <val
            >high</val>, <val>medium</val> or <val>low</val>. 
            In situations where a more detailed or nuanced indication is required, it can instead supply a probability value between <val
            >0</val> (minimal
            probability) and <val
            >1</val> (maximal probability). Other more sophisticated mechanisms are discussed in chapter <ptr
              target="#CE"
            />.
          </p>
          <p>The <att
            >resp</att> attribute is used to indicate the person or organization considered responsible  for some aspects
            of the information encoded by an element. For example, the preceding example might be revised as follows to indicate the editors responsible
            for the two corrections:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-at"
              source="#pythonBrian"
            >
            ... <corr cert="high" resp="#ed1">peacemakers</corr>
              <corr cert="low" resp="#ed2">placemakers</corr>...</egXML>
            When a more detailed or nuanced representation of responsibility is required, it is recommended that the element
            indicated by the <att
            >resp</att> attribute should not be a generic agent (for example a <gi
            >person</gi> or <gi>org</gi>) 
            but a more precise element such as <gi>respStmt</gi>, <gi
            >author</gi>, or <gi>editor</gi> which can document the 
            exact role played by the agent. In the following example, we indicate that the correction of <val
            >n</val> to <val>u</val>
            was made by a particular named transcriber:
            <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAso-egXML-xh"
              source="#TAYLOR"
            >
              <!-- in the <text> ... -->
              <lg>
                <!-- ... -->
                <l>Punkes, Panders, baſe extortionizing 
                  sla<choice><sic>n</sic><corr
                      resp="#JENSJ"
                    >u</corr></choice>es,</l>
                <!-- ... -->
              </lg>
              <!-- in the <teiHeader> ... -->
              <!-- ... -->
              <respStmt xml:id="JENSJ">
                <resp>Transcriber</resp>
                <name>Janelle Jenstad</name>
              </respStmt>
            </egXML>
            Pointing to multiple <gi
            >respStmt</gi>s allows the encoder to specify clearly each of the roles played in part of a TEI file (creating, transcribing, encoding, editing, proofing etc.). 
           If appropriate, the <gi>name</gi> element inside a <gi
            >respStmt</gi> may also be associated with a more detailed <gi
            >person</gi>
            or <gi>org</gi> element using methods discussed in chapter <ptr
              target="#ND"
            />.</p>
        </div>
        
        <div xml:id="STGAba">
          <head>Evaluation of Links</head>
          <p
          >Several TEI elements carry attributes whose values are defined as <code
            >anyURI</code>,
            meaning that such attributes supply a link or pointer, typically expressed as a URL.
            Like other XML applications, the TEI allows use of a special attribute to set the
            context within which relative URLs are to be evaluated. The global attribute
              <att
            >xml:base</att> is defined as part of the XML specification and belongs to the XML
            namespace rather than the TEI namespace. We do not describe it in detail here: reference
            information about <att>xml:base</att> is provided by <ptr
              target="#XMLBASE"
            />
          </p>
          <p>In essence <att
            >xml:base</att> is used to set a context for all relative URLs within
            the scope of the element on which it is specified. For example: <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAba-egXML-fd"
              source="#UND"
            >
              <body>
                <div xml:base="http://www.example.org/somewhere.xml">
                  <p><!--... -->
                    <ptr target="elsewhere.xml" />
                    <!--... -->
                  </p>
                </div>
                <div>
                  <p><!--... -->
                    <ptr target="elsewhere.xml" />
                    <!--... -->
                  </p>
                </div>
              </body></egXML>The first <gi
            >ptr</gi> element here is within the scope of a
              <gi>div</gi> which supplies a value for <att
            >xml:base</att>; its target is therefore
            to be found at <code
            >http://www.example.org/elsewhere.xml</code>. The second
              <gi>ptr</gi>, however, is within the scope of a <gi
            >div</gi> which does not change the
            default context, and its target is therefore a document in the same directory as the current
            document. </p>
          <p>The <att
            >xml:base</att> attribute is intended to enable the stable resolution of
            relative URIs in a document after that document's context may have changed (for example as a
            result of being embedded in another document via XInclude). Setting the <att
            >xml:base</att>
            simply as a way to allow encoders to write shorter URIs is not recommended. In
            particular, <att
            >xml:base</att> may cause ambiguity as to the referent of same-document
            references in the form <code>#id</code> (where <code
            >id</code> is an <att>xml:id</att>).
            <ref
              target="https://tools.ietf.org/html/rfc3986#section-4.4"
            >RFC 3986</ref> states that
            URIs of this type should not result in the loading of a different document. The RFC
            therefore assumes that such references are internal to the document in which they are located. 
            Using <att
            >xml:base</att> to denote arbitrary external bases while also using same-document 
            references may mean that software agents deal with these links in unexpected and
            inconsistent ways. Further discussion of this attribute and its effect on TEI linking methods 
            is provided in chapter <ptr target="#SA" />. </p>
        </div>
        <div xml:id="STGAxs">
          <head>XML Whitespace</head>
          <p>The global attribute <att
            >xml:space</att> provides a mechanism for indicating to
            systems processing an XML file how they should treat whitespace, that is, any sequences
            of consecutive tab (#x09), space (#x20), carriage return (#x0D) or linefeed (#x0A)
            characters. Like <att
            >xml:id</att> this attribute is defined as part of the XML
            specification and belongs to the XML namespace rather than the TEI namespace. Complete
            information about this attribute is provided by <ref
              target="https://www.w3.org/TR/REC-xml/#sec-white-space"
            >section 2.10 of the XML
              Specification</ref>; here we provide a summary of how its use affects users of the TEI
            scheme.</p>
          <p>The <att
            >xml:space</att> attribute has only two permitted values: <val
            >preserve</val>
            and <val
            >default</val>. The first indicates that whitespace in a text node—every
            carriage return, every tab, etc.—should be maintained as is when the document is
            processed. The second (which is implied when the attribute is not supplied), indicates
            that whitespace should be handled <soCalled
            >as appropriate</soCalled>. Exactly what is
            deemed appropriate is left unspecified by the XML Recommendation. </p>
          <p
          >These Guidelines assume one of two different ways of processing whitespace will apply
            in a given case, depending on an element's content model. For an element that can
            contain only other elements with no intervening non-whitespace characters, whitespace is
            considered to have no semantic significance, and should therefore be discarded by a
            processor. For example, in a <gi>choice</gi> element, such as <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAxs-egXML-yq"
            >
              <choice>
                <sic>1724</sic>
                <corr>1728</corr>
              </choice>
            </egXML> since non-whitespace text is not permitted between the <gi
            >choice</gi>
            start-tag and the <gi>sic</gi> tags or between the <gi
            >sic</gi> and <gi>corr</gi> tags,
            any whitespace found there has no significance and can be ignored completely by a
            processor.</p>
          <p>Similarly, the <gi
            >address</gi> element has a content model containing only elements:
            any punctuation or whitespace required between the lines of an address must therefore be
            supplied by the processor, as any whitespace present in the input document will be
            ignored. </p>
          <p
          >Elements with content models of this type are comparatively unusual in the TEI: a list
            of them is provided in the TEI release file <ident
              type="file"
            >stripspace.xsl.model</ident>, formatted there for use as an <gi
            >xsl:strip-space</gi>
            command for XSL stylesheets.</p>
          <p
          >Most TEI elements permit what is known as mixed-content: that is, they can contain both
            text and other elements. Here the assumption of these Guidelines is that whitespace will
            be normalized. This means that all space, carriage return, linefeed, and tab characters
            are converted into spaces, all consecutive spaces are then deleted and replaced by one
            space, and then space immediately after a start-tag or immediately before an end-tag is
            deleted. The result is that this encoding, <egXML
              xmlns="http://www.tei-c.org/ns/Examples"
              xml:id="STGAxs-egXML-co"
            >
              <persName>
                <forename>Edward</forename>
                <forename>George</forename>
                <surname type="linked">Bulwer-Lytton</surname>, <roleName
                >Baron Lytton of
                    <placeName>Knebworth</placeName>
                </roleName>
              </persName>
            </egXML> would be rendered as <q
            >Edward George Bulwer-Lytton, Baron Lytton of
              Knebworth</q>. The space before his name has been removed, a space is included between
            his forenames, the comma is preserved, and the newlines within his name have all been
            removed. </p>
          <!--
<p>The <gi>persName</gi> element is a mixed-content element; punctuation
such as the
comma in the above example lies outside any of the child elements. The
<gi>address</gi> element, on the other hand, is like <gi>list</gi> and
<gi>choice</gi>, a
structured element. (These three are included in stripspace.xsl.model.) No
punctuation is allowed outside the elements within <gi>address</gi>, and
the
presumed processing behavior is that any space between its components will
get removed. An application processing an <gi>address</gi> element is then
responsible for adding any necessary space or punctuation between the
components of the address. Treating a structured element as a
mixed-content
one, or vice versa, should be done with care. </p>
-->
          <p
          >If the default treatment described above is not appropriate for a mixed content
            element, the processing required may be described in the <gi
            >encodingDesc</gi> element
            of the TEI header, but generic XML processing tools may not take note of this. </p>
          <p>Alternatively, the <att
            >xml:space</att> attribute may be supplied with a value of
              <val
            >preserve</val> in order to indicate that every space, tab, carriage return and
            linefeed character found within that element in the document being processed is
            significant. Typically, the result of that processing will be to retain the whitespace
            characters in the output. Thus if the above example began <tag
            >persName
              xml:space="preserve"</tag>, the resulting text would most likely be rendered over five
            lines, indented, and with a blank line following. </p>
          <p>The <code
            >xml:space="preserve"</code> attribute is rarely used in TEI documents because
            such layout features are generally captured with less risk and more precision by using
            native TEI elements such as <gi>lb</gi> or <gi
            >space</gi>, or by using the renditional
            attributes described in section <ptr target="#STGAre" />.</p></div>
        <div xml:id="STGAothers"><head
          >Other Globally Available Attributes</head>
          <p
          >The following table lists for convenience other potentially available global attributes.
           The table specifies the name of the attribute class providing the attributes concerned, the module which must
           be included in a schema if the attributes are to be made available, and the section of these Guidelines
           where the class is discussed.
           <table xml:id="STGAothers-table-te">
             <row role="label"><cell>class name</cell><cell
                >module name</cell><cell>see further</cell></row>
             <row><cell>att.global.linking</cell><cell>linking</cell><cell><ptr
                    target="#SA"
                  /></cell></row>
             <row><cell>att.global.analytic</cell><cell>analysis</cell><cell
                ><ptr target="#AI" /></cell></row>             
             <row><cell>att.global.facs</cell><cell>transcr</cell><cell><ptr
                    target="#PHFAX"
                  /></cell></row> 
             <row><cell>att.global.change</cell><cell>transcr</cell><cell><ptr
                    target="#PH-changes"
                  /></cell></row> 
       </table>
         </p>
          <specGrp xml:id="DSTECAT" n="Attribute classes">
            <!--
                This specification group should contain all the
                attribute class specifications that are part of the
                "tei" module.

                The only true requirement is that the specification of
                a class (call it B) that is a member of another class
                (call it A) must be specified _after_ the class of
                which it is a member. That is, A must come before B.

                But we would like the list to be as readable as
                possible. Thus we specify the classes that are NOT
                members of another class first, in set 1. Then, in set
                2, we specify those classes that are a member of a
                class in set 1. Then, in set 3, we specify those that
                are a member of a class in set 2. (We have not needed
                a set 4 yet, but might someday.)

                Within each set classes are specified in alpahabetic
                order.
            -->

            <!-- set 1: those attr classes that are not members of another attr class -->
            <xi:include href="../../Specs/att.anchoring.xml" />

            <xi:include href="../../Specs/att.ascribed.xml" />
            <xi:include href="../../Specs/att.breaking.xml" />
            <xi:include href="../../Specs/att.cReferencing.xml" />
            <xi:include href="../../Specs/att.canonical.xml" />
            <xi:include href="../../Specs/att.citing.xml" />
            <xi:include href="../../Specs/att.cmc.xml" />
            <xi:include href="../../Specs/att.datable.custom.xml" />
            <xi:include href="../../Specs/att.datable.w3c.xml" />
            <xi:include href="../../Specs/att.datcat.xml" />
            <xi:include href="../../Specs/att.declarable.xml" />
            <xi:include href="../../Specs/att.declaring.xml" />
            <xi:include href="../../Specs/att.docStatus.xml" />
            <xi:include href="../../Specs/att.duration.w3c.xml" />
            <xi:include href="../../Specs/att.editLike.xml" />
            <xi:include href="../../Specs/att.edition.xml" />
            <xi:include href="../../Specs/att.fragmentable.xml" />
            <xi:include href="../../Specs/att.global.rendition.xml" />
            <xi:include href="../../Specs/att.global.responsibility.xml" />
            <xi:include href="../../Specs/att.global.source.xml" />
            <xi:include href="../../Specs/att.indentation.xml" />
            <xi:include href="../../Specs/att.internetMedia.xml" />
            <xi:include href="../../Specs/att.interpLike.xml" />
            <xi:include href="../../Specs/att.measurement.xml" />
            <xi:include href="../../Specs/att.milestoneUnit.xml" />
            <xi:include href="../../Specs/att.notated.xml" />
            <xi:include href="../../Specs/att.placement.xml" />
            <xi:include href="../../Specs/att.pointing.xml" />
            <xi:include href="../../Specs/att.ranging.xml" />
            <xi:include href="../../Specs/att.resourced.xml" />
            <xi:include href="../../Specs/att.scope.xml" />
            <xi:include href="../../Specs/att.scoping.xml" />
            <xi:include href="../../Specs/att.sortable.xml" />
            <xi:include href="../../Specs/att.spanning.xml" />
            <xi:include href="../../Specs/att.styleDef.xml" />
            <xi:include href="../../Specs/att.tableDecoration.xml" />
            <xi:include href="../../Specs/att.typed.xml" />
            <xi:include href="../../Specs/att.written.xml" />
            <!-- set 2: attr classes that are a member of a class that is not itself
                 a member of another attr class, and thus is listed above -->
            <xi:include href="../../Specs/att.ascribed.directed.xml" />
            <xi:include href="../../Specs/att.datable.xml" />
            <xi:include href="../../Specs/att.dimensions.xml" />
            <xi:include href="../../Specs/att.divLike.xml" />
            <xi:include href="../../Specs/att.duration.xml" />
            <xi:include href="../../Specs/att.global.xml" />
            <xi:include href="../../Specs/att.handFeatures.xml" />
            <xi:include href="../../Specs/att.media.xml" />
            <xi:include href="../../Specs/att.naming.xml" />
            <xi:include href="../../Specs/att.pointing.group.xml" />
            <xi:include href="../../Specs/att.segLike.xml" />
            <xi:include href="../../Specs/att.transcriptional.xml" />
            <!-- set 3: attr classes that are a member of a class in set 2 -->
            <xi:include href="../../Specs/att.damaged.xml" />
            <xi:include href="../../Specs/att.timed.xml" />
          </specGrp>
        </div>
      </div>
    </div>
    <div type="div2" xml:id="STECCM">
      <head>Model Classes</head>
      <p
      >As noted above, the members of a given TEI model class share the property that they can all
        appear in the same location within a document. Wherever possible, the content model of a TEI
        element is expressed not directly in terms of specific elements, but indirectly in terms of
        particular model classes. This makes content models simpler and more consistent; it also
        makes them much easier to understand and to modify.</p>
      <p
      >Like attribute classes, model classes may have subclasses or superclasses. Just as elements
        inherit from a class the ability to appear in certain locations of a document (wherever the
        class can appear), so all members of a subclass inherit the ability to appear wherever any
        superclass can appear. To some extent, the class system thus provides a way of reducing the
        whole TEI galaxy of elements into a tidy hierarchy. This is however not entirely the
        case.</p>
      <p
      >In fact, the nature of a given class of elements can be considered along two dimensions: as
        noted, it defines a set of places where the class members are permitted within the document
        hierarchy; it also implies a semantic grouping of some kind. For example, the very large
        class of elements which can appear within a paragraph comprises a number of other classes,
        all of which have the same structural property, but which differ in their field of
        application. Some are related to highlighting, while others relate to names or places, and
        so on. In some cases, the <soCalled
        >set of places where class members are
          permitted</soCalled> is very constrained: it may just be within one specific element, or
        one class of element, for example. In other cases, elements may be permitted to appear in
        very many places, or in more than one such set of places.</p>
      <p
      >These factors are reflected in the way that model classes are named. If a model class has a
        name containing <val>part</val>, such as <ident
          type="class"
        >model.divPart</ident> or <ident
          type="class"
        >model.biblPart</ident> then it is primarily defined in terms of its
        structural location. For example, those elements (or classes of element) which appear as
        content of a <gi>div</gi> constitute the <ident
          type="class"
        >model.divPart</ident> class;
        those which appear as content of a <gi>bibl</gi> constitute the <ident
          type="class"
        >model.biblPart</ident> class. If, however, a model class has a name containing
          <val>like</val>, such as <ident
          type="class"
        >model.biblLike</ident> or <ident
          type="class"
        >model.nameLike</ident>, the implication is that its members all have some additional
        semantic property in common, for example containing a bibliographic description, or
        containing some form of name, respectively. These semantically-motivated classes often
        provide a useful way of dividing up large structurally-motivated classes: for example, the
        very general structural class <ident
          type="class"
        >model.pPart.data</ident> (<soCalled>data
          elements that form part of a paragraph</soCalled>) has four semantically-motivated member
        classes (<ident type="class">model.addressLike</ident>, <ident
          type="class"
        >model.dateLike</ident>, <ident
          type="class"
        >model.measureLike</ident>, and <ident
          type="class"
        >model.nameLike</ident>), the last of these being itself a superclass with
        several members.</p>
      <p>Although most classes are defined by the <ident
          type="module"
        >tei</ident> infrastructure
        module, a class cannot be populated unless some other specific module is included in a
        schema, since element declarations are contained by modules. Classes are not declared
          <soCalled
        >top down</soCalled>, but instead gain their members as a consequence of
        individual elements' declaration of their membership. The same class may therefore contain
        different members, depending on which modules are active. Consequently, the content model of
        a given element (being expressed in terms of model classes) may differ depending on which
        modules are active. </p>
      <p
      >Some classes contain only a single member, even when all modules are loaded. One reason for
        declaring such a class is to make it easier for a customization to add new member elements
        in a specific place, particularly in areas where the TEI does not make fully elaborated
        proposals. For example, the TEI class <ident
          type="class"
        >model.rdgLike</ident>, initially
        empty, is expanded by the <ident
          type="module"
        >textcrit</ident> module to include just the
        TEI <gi
        >rdg</gi> element. A project wishing to add an alternative way of structuring
        text-critical information could do so by defining their own elements and adding it to this
        class.</p>
      <p
      >Another reason for declaring single-member classes is where the class members are not
        needed in all documents, but appear in the same place as elements which are very frequently
        required. For example, the specialized element <gi
        >g</gi> used to represent a non-Unicode
        character or glyph is provided as the only member of the <ident
          type="class"
        >model.gLike</ident> class when the <ident
          type="module"
        >gaiji</ident> module is added to
        a schema. References to this class are included in almost every content model, since if it
        is used at all the <gi
        >g</gi> must be available wherever text is available; however these
        references have no effect unless the gaiji module is loaded.</p>
      <p
      >At the other end of the scale, a few of the classes predefined by the tei module are
        subsequently populated with very many members. For example, the class <ident
          type="class"
        >model.pPart.edit</ident> groups all the classes of element for simple editorial
        correction and transcription which can appear within a <gi
        >p</gi> or paragraph element. The
          <ident
          type="module"
        >core</ident> module alone adds more than fifty elements to this
        class; the <ident
          type="module"
        >namesdates</ident> module adds another twenty, as does the
          <ident type="module">tagdocs</ident> module. Since the <gi
        >p</gi> element is one of the
        basic building blocks of a TEI document it is not surprising that each module will need to
        add elements to it. The class system here provides a very convenient way of controlling the
        resulting complexity. Typically, elements are not added directly to these very general
        classes, but via some intermediate semantically-motivated class. </p>
      <p
      >Just as there are a few classes which have a single member, so there are some classes which
        are used only once in the TEI architecture. These classes, which have no superclass and
        therefore do not fit into the class hierarchy defined here, are a convenient way of
        maintaining elements which are highly structured internally, but which appear from the
        outside to be uniform objects like others at the same level.<note
          place="bottom"
        >In former
          editions of these Guidelines, such elements were known metaphorically as
            <soCalled
          >crystals</soCalled>.</note> Members of such classes can only ever appear
        within one element, or one class of elements. For example, the class <ident
          type="class"
        >model.addrPart</ident> is used only to express the content model for the element
          <gi
        >address</gi>; it references some other classes of elements, which can appear
        elsewhere, and also some elements which can only appear inside an address.</p>
      <div xml:id="STBTC">
        <head>Informal Element Classifications </head>
        <p
        >Most TEI elements may also be informally classified as belonging to one of the following
          groupings: <list type="gloss">
            <label><term>divisions</term></label>
            <item
            >high level, possibly self-nesting, major divisions of texts. These elements
              populate such classes as <ident
                type="class"
              >model.divLike</ident> or <ident
                type="class"
              >model.div1Like</ident>, and typically form the largest component units
              of a text. </item>
            <label><term>chunks</term>
            </label>
            <item
            >elements such as paragraphs and other paragraph-level elements, which can appear
              directly within texts or within divisions of them, but not (usually) within other
              chunks. These elements populate the class <ident
                type="class"
              >model.divPart</ident>,
              either directly or by means of other classes such as <ident
                type="class"
              >model.pLike</ident> (paragraph-like elements), <ident
                type="class"
              >model.entryLike</ident>, etc.</item>
            <label><term>phrase-level elements</term>
            </label>
            <item
            >elements such as highlighted phrases, book titles, or editorial corrections which
              can occur only within chunks, but not between them (and thus cannot appear directly
              within a division). These elements populate the class <ident
                type="class"
              >model.phrase</ident>.<note
                place="bottom"
              >Note that in this context,
                  <term
                >phrase</term> means any string of characters, and can apply to individual
                words, parts of words, and groups of words indifferently; it does not refer only to
                linguistically-motivated phrasal units. This may cause confusion for readers
                accustomed to applying the word in a more restrictive sense.</note></item>
          </list>
        </p>
        <p
        >The TEI also identifies two further groupings derived from these three: <list
            type="gloss"
          >
            <label><term>inter-level elements</term></label>
            <item
            >elements such as lists, notes, quotations, etc. which can appear either between
              chunks (as children of a <gi
              >div</gi>) or within them; these elements populate the
              class <ident
                type="class"
              >model.inter</ident>. Note that this class is not a superset
              of the <ident type="class">model.phrase</ident> and <ident
                type="class"
              >model.divPart</ident> classes but rather a distinct grouping of elements which are
              both chunk-like and phrase-like. However, the classes <ident
                type="class"
              >model.phrase</ident>, <ident
                type="class"
              >model.pLike</ident>, and <ident
                type="class"
              >model.inter</ident> are all disjoint.</item>
            <label><term>components</term>
            </label>
            <item
            >elements which can appear directly within texts or text divisions; this is a
              combination of the inter- and chunk- level elements defined above. These elements
              populate the class <ident
                type="class"
              >model.common</ident>, which is defined as a
              superset of the classes <ident
                type="class"
              >model.divPart</ident>, <ident
                type="class"
              >model.inter</ident>, and (when the dictionary module is included in a schema)
                <ident type="class">model.entryLike</ident>.</item>
          </list> Broadly speaking, the front, body, and back of a text each comprises a series of
          components, optionally grouped into divisions. </p>
        <p
        >As noted above, some elements do not belong to any model class, and some model classes
          are not readily associated with any of the above informal groupings. However, over
          two-thirds of the <?insert totalElements?> elements defined in the present edition of
          these Guidelines are classified in this way, and future editions of these recommendations
          will extend and develop this classification scheme.</p>
        <p>A complete alphabetical list of all model classes is provided in <ptr
            target="#REF-CLASSES-MODEL"
          />.</p>
        <!-- all model class declarations: nb order is critical -->
        <!-- inline things -->
        <xi:include href="../../Specs/model.nameLike.agent.xml" />
        <xi:include href="../../Specs/model.segLike.xml" />
        <xi:include href="../../Specs/model.hiLike.xml" />
        <xi:include href="../../Specs/model.emphLike.xml" />
        <xi:include href="../../Specs/model.highlighted.xml" />
        <xi:include href="../../Specs/model.dateLike.xml" />
        <xi:include href="../../Specs/model.dimLike.xml" />
        <xi:include href="../../Specs/model.measureLike.xml" />
        <xi:include href="../../Specs/model.egLike.xml" />
        <xi:include href="../../Specs/model.graphicLike.xml" />
        <xi:include href="../../Specs/model.offsetLike.xml" />
        <xi:include href="../../Specs/model.pPart.msdesc.xml" />
        <xi:include href="../../Specs/model.pPart.editorial.xml" />
        <xi:include href="../../Specs/model.pPart.transcriptional.xml" />
        <xi:include href="../../Specs/model.pPart.edit.xml" />
        <xi:include href="../../Specs/model.linePart.xml" />
        <xi:include href="../../Specs/model.ptrLike.xml" />
        <xi:include href="../../Specs/model.lPart.xml" />
        <xi:include href="../../Specs/model.global.meta.xml" />
        <xi:include href="../../Specs/model.milestoneLike.xml" />
        <xi:include href="../../Specs/model.gLike.xml" />
        <xi:include href="../../Specs/model.oddDecl.xml" />
        <xi:include href="../../Specs/model.oddRef.xml" />
        <xi:include href="../../Specs/model.phrase.xml.xml" />
        <xi:include href="../../Specs/model.specDescLike.xml" />
        <!-- inter level -->
        <xi:include href="../../Specs/model.biblLike.xml" />
        <xi:include href="../../Specs/model.headLike.xml" />
        <xi:include href="../../Specs/model.labelLike.xml" />
        <xi:include href="../../Specs/model.listLike.xml" />
        <xi:include href="../../Specs/model.noteLike.xml" />
        <xi:include href="../../Specs/model.lLike.xml" />
        <xi:include href="../../Specs/model.pLike.xml" />
        <!-- used by model.divPart -->
        <xi:include href="../../Specs/model.stageLike.xml" />
        <xi:include href="../../Specs/model.featureVal.complex.xml" />
        <xi:include href="../../Specs/model.featureVal.single.xml" />
        <xi:include href="../../Specs/model.entryPart.xml" />
        <xi:include href="../../Specs/model.entryPart.top.xml" />
        <xi:include href="../../Specs/model.eventLike.xml" />
        <xi:include href="../../Specs/model.global.edit.xml" />
        <xi:include href="../../Specs/model.global.spoken.xml" />
        <xi:include href="../../Specs/model.divPart.xml" />
        <xi:include href="../../Specs/model.persStateLike.xml" />
        <xi:include href="../../Specs/model.personLike.xml" />
        <xi:include href="../../Specs/model.personPart.xml" />
        <xi:include href="../../Specs/model.placeNamePart.xml" />
        <xi:include href="../../Specs/model.placeStateLike.xml" />
        <xi:include href="../../Specs/model.orgPart.xml" />
        <xi:include href="../../Specs/model.publicationStmtPart.agency.xml" />
        <xi:include href="../../Specs/model.publicationStmtPart.detail.xml" />
        <xi:include href="../../Specs/model.availabilityPart.xml" />
        <xi:include href="../../Specs/model.certLike.xml" />
        <xi:include href="../../Specs/model.descLike.xml" />
        <xi:include href="../../Specs/model.identEquiv.xml" />
        <xi:include href="../../Specs/model.identSynonyms.xml" />
        <xi:include href="../../Specs/model.quoteLike.xml" />
        <xi:include href="../../Specs/model.attributable.xml" />
        <xi:include href="../../Specs/model.rdgLike.xml" />
        <xi:include href="../../Specs/model.respLike.xml" />
        <xi:include href="../../Specs/model.divWrapper.xml" />
        <xi:include href="../../Specs/model.divTopPart.xml" />
        <xi:include href="../../Specs/model.divTop.xml" />
        <xi:include href="../../Specs/model.frontPart.drama.xml" />
        <xi:include href="../../Specs/model.pLike.front.xml" />
        <xi:include href="../../Specs/model.divBottomPart.xml" />
        <xi:include href="../../Specs/model.divBottom.xml" />
        <xi:include href="../../Specs/model.titlepagePart.xml" />
        <xi:include href="../../Specs/model.msQuoteLike.xml" />
        <xi:include href="../../Specs/model.msItemPart.xml" />
        <xi:include href="../../Specs/model.choicePart.xml" />
        <xi:include href="../../Specs/model.recordingPart.xml" />
        <!-- in TS-->
        <xi:include href="../../Specs/model.imprintPart.xml" />
        <xi:include href="../../Specs/model.catDescPart.xml" />
        <xi:include href="../../Specs/model.settingPart.xml" />
        <xi:include href="../../Specs/model.textDescPart.xml" />
        <xi:include href="../../Specs/model.castItemPart.xml" />
        <xi:include href="../../Specs/model.physDescPart.xml" />
        <xi:include href="../../Specs/model.addressLike.xml" />
        <xi:include href="../../Specs/model.nameLike.xml" />
        <xi:include href="../../Specs/model.persNamePart.xml" />
        <!-- from ND -->
        <xi:include href="../../Specs/model.global.xml" />
        <xi:include href="../../Specs/model.featureVal.xml" />
        <xi:include href="../../Specs/model.biblPart.xml" />
        <xi:include href="../../Specs/model.frontPart.xml" />
        <!-- These classes refer only to level 1 or to primitive lowlevel classes or to elements -->
        <xi:include href="../../Specs/model.addrPart.xml" />
        <xi:include href="../../Specs/model.pPart.data.xml" />
        <xi:include href="../../Specs/model.inter.xml" />
        <xi:include href="../../Specs/model.cmc.xml" />
        <xi:include href="../../Specs/model.common.xml" />
        <!-- needs model.inter -->
        <xi:include href="../../Specs/model.phrase.xml" />
        <!-- needs model.phrase -->
        <xi:include href="../../Specs/model.paraPart.xml" />
        <xi:include href="../../Specs/model.limitedPhrase.xml" />
        <xi:include href="../../Specs/model.divLike.xml" />
        <xi:include href="../../Specs/model.divGenLike.xml" />
        <xi:include href="../../Specs/model.div1Like.xml" />
        <xi:include href="../../Specs/model.div2Like.xml" />
        <xi:include href="../../Specs/model.div3Like.xml" />
        <xi:include href="../../Specs/model.div4Like.xml" />
        <xi:include href="../../Specs/model.div5Like.xml" />
        <xi:include href="../../Specs/model.div6Like.xml" />
        <xi:include href="../../Specs/model.div7Like.xml" />
        <!-- remainder are left overs -->
        <xi:include href="../../Specs/model.annotationLike.xml" />
        <xi:include href="../../Specs/model.annotationPart.body.xml" />
        <xi:include href="../../Specs/model.applicationLike.xml" />
        <xi:include href="../../Specs/model.teiHeaderPart.xml" />
        <xi:include href="../../Specs/model.sourceDescPart.xml" />
        <xi:include href="../../Specs/model.encodingDescPart.xml" />
        <xi:include href="../../Specs/model.editorialDeclPart.xml" />
        <xi:include href="../../Specs/model.profileDescPart.xml" />
        <xi:include href="../../Specs/model.standOffPart.xml" />
      </div>
    </div>
  </div>
  <div type="div2" xml:id="STmacros">
    <head>Macros</head>
    <p
    >The infrastructure module defined by this chapter also declares a number of
        <term
      >macros</term>, or shortcut names for frequently occurring parts of other declarations.
      Macros are used in two ways in the TEI scheme: to stand for frequently-encountered content
      models, or parts of content models (<ptr
        target="#STECST"
      />); and to stand for attribute
      datatypes (<ptr
        target="#DTYPES"
      />).<!--Macros are implemented
as patterns in the RELAX NG schema fragments, and as parameter
entities in the XML DTD fragments.--></p>
    <div type="div3" xml:id="STECST">
      <head>Standard Content Models</head>
      <p
      >As far as possible, the TEI schemas use the following set of frequently-encountered content
        models to help achieve consistency among different elements. <specList>
          <specDesc key="macro.paraContent" />
          <specDesc key="macro.limitedContent" />
          <specDesc key="macro.phraseSeq" />
          <specDesc key="macro.phraseSeq.limited" />
          <specDesc key="macro.specialPara" />
          <specDesc key="macro.xtext" />
        </specList>
      </p>
      <!-- MDH 2013-04-25: Processing instructions to insert content per 
      https://sourceforge.net/p/tei/bugs/512/. -->
<!--    NOTE: These "insert" processing instructions are processed in P5/Utilities/expand.xsl.  -->
      <p
      >The present version of the TEI Guidelines includes some <?insert totalElements?> different
        elements. <ptr
          target="#tab-content-models"
        /> shows, in descending order of frequency, the
        seven most commonly used content models.<?insert tab-content-models?></p>
      <specGrp>
        <xi:include href="../../Specs/macro.abContent.xml" />
        <xi:include href="../../Specs/macro.paraContent.xml" />
        <xi:include href="../../Specs/macro.limitedContent.xml" />
        <xi:include href="../../Specs/macro.phraseSeq.xml" />
        <xi:include href="../../Specs/macro.phraseSeq.limited.xml" />
        <xi:include href="../../Specs/macro.specialPara.xml" />
        <xi:include href="../../Specs/macro.xtext.xml" />
      </specGrp>
    </div>
    <div type="div3" xml:id="DTYPES">
      <head>Datatype Specifications</head>
      <p
      >The values which attributes may take in a TEI schema are defined, for the most part, by
        reference to a TEI <term
        >datatype specification</term>. Each such specification is defined
        in terms of other primitive datatypes, derived mostly from <ref
          target="#XSD2"
        >W3C Schema
          Datatypes</ref>, literal values, or other datatypes. This indirection makes it possible
        for a TEI application to set constraints either globally or in individual cases, by
        redefining the datatype definition or the reference to it respectively. In some cases, the
        TEI datatype includes additional usage constraints which cannot be enforced by existing
        schema languages, although a TEI-compliant processor should attempt to validate them (see
        further discussion in chapter <ptr target="#CF" />).</p>
      <p>The following element is used to define a TEI datatype: <specList>
          <specDesc key="dataSpec" />
        </specList>
      </p>
      <p
      >TEI-defined datatypes may be grouped into those which define normalized values for numeric
        quantities, probabilities, or temporal expressions, those which define various kinds of
        shorthand codes or keys, and those which define pointers or links.</p>
      <p
      >The following datatypes are used for attributes which are intended to hold normalized
        values of various kinds. First, expressions of quantity or probability: <specList
        >
          <specDesc key="teidata.certainty" />
          <specDesc key="teidata.probability" />
          <specDesc key="teidata.numeric" />
          <specDesc key="teidata.interval" />
          <specDesc key="teidata.count" />
        </specList>
      </p>
      <p>Examples of attributes using the <ident
          type="datatype"
        >teidata.probability</ident>
        datatype include <att>degree</att> on <gi>damage</gi> or <gi
        >certainty</gi>; examples of
          <ident type="datatype">teidata.numeric</ident> include <att
        >quantity</att> on members of
        the <ident type="class">att.measurement</ident> class or <att
        >value</att> on
          <gi>numeric</gi>; examples of <ident
          type="datatype"
        >teidata.count</ident> include
          <att>cols</att> on <gi>cell</gi> and <gi>table</gi>.</p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-1"
        n="Numeric Datatypes"
      >
        <xi:include href="../../Specs/teidata.certainty.xml" />
        <xi:include href="../../Specs/teidata.probability.xml" />
        <xi:include href="../../Specs/teidata.numeric.xml" />
        <xi:include href="../../Specs/teidata.interval.xml" />
        <xi:include href="../../Specs/teidata.count.xml" />
      </specGrp>
      <p
      >Next, the datatypes used for attributes which are intended to hold normalized dates or
        times, durations, truth values, and language identifiers: <specList>
          <specDesc key="teidata.duration.w3c" />
          <!-- see ND <specDesc key="teidata.duration.iso"/> -->
          <specDesc key="teidata.temporal.w3c" />
          <!-- temporary working placement -->
          <specDesc key="teidata.temporal.working" />
          <!-- see ND <specDesc key="teidata.temporal.iso"/> -->
          <specDesc key="teidata.truthValue" />
          <specDesc key="teidata.xTruthValue" />
          <specDesc key="teidata.language" />
        </specList>
      </p>
      <p>Note that in each of these cases the values used are those
      recommended by existing international standards: ISO 8601 as
      profiled by <ref target="#XSD2">XML Schema Part 2: Datatypes
      Second Edition</ref> in the case of durations, times, and
      date; W3C Schema datatypes in the case of truth values; and BCP
      47 in the case of language<!--; and ISO 5218 in the case of
      sex-->.</p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-2"
        n="Normalized Datatypes"
      >
        <xi:include href="../../Specs/teidata.temporal.w3c.xml" />
        <xi:include href="../../Specs/teidata.temporal.working.xml" />
        <!-- included in ND <xi:include href="../../Specs/teidata.duration.iso.xml"/> -->
        <!-- included in ND <xi:include href="../../Specs/teidata.temporal.iso.xml"/> -->
        <xi:include href="../../Specs/teidata.duration.w3c.xml" />
        <xi:include href="../../Specs/teidata.truthValue.xml" />
        <xi:include href="../../Specs/teidata.xTruthValue.xml" />
        <xi:include href="../../Specs/teidata.language.xml" />
      </specGrp>
      <p>The following datatypes have more specialized uses: <specList>
          <specDesc key="teidata.namespace" />
          <specDesc key="teidata.namespaceOrName" />
          <specDesc key="teidata.outputMeasurement" />
          <specDesc key="teidata.pattern" />
          <specDesc key="teidata.point" />
          <specDesc key="teidata.pointer" />
          <specDesc key="teidata.authority" />
          <specDesc key="teidata.version" />
          <specDesc key="teidata.versionNumber" />
          <specDesc key="teidata.replacement" />
          <specDesc key="teidata.xpath" />
        </specList>
      </p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-3"
        n="Notation and pointer datatypes"
      >
        <xi:include href="../../Specs/teidata.namespace.xml" />
        <xi:include href="../../Specs/teidata.namespaceOrName.xml" />
        <xi:include href="../../Specs/teidata.outputMeasurement.xml" />
        <xi:include href="../../Specs/teidata.pattern.xml" />
        <xi:include href="../../Specs/teidata.point.xml" />
        <xi:include href="../../Specs/teidata.pointer.xml" />
        <xi:include href="../../Specs/teidata.authority.xml" />
        <xi:include href="../../Specs/teidata.version.xml" />
        <xi:include href="../../Specs/teidata.versionNumber.xml" />
        <xi:include href="../../Specs/teidata.replacement.xml" />
        <xi:include href="../../Specs/teidata.xpath.xml" />
      </specGrp>
      <p
      >By far the largest number of TEI attributes take values which are coded values or names of
        some kind. These values may be constrained or defined in a number of different ways, each of
        which is given a different name, as follows: <specList>
          <specDesc key="teidata.word" />
          <specDesc key="teidata.text" />
          <specDesc key="teidata.name" />
          <specDesc key="teidata.enumerated" />
          <specDesc key="teidata.gender" />
          <specDesc key="teidata.sex" />
          <specDesc key="teidata.xmlName" />
          <specDesc key="teidata.prefix" />
        </specList>
      </p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.word</ident>, such as <att>age</att> on
          <gi
        >person</gi>, are used to supply an identifier expressed as any kind of single token or
        word. The TEI places a few constraints on the characters which may be used for this purpose:
        only Unicode characters classified as letters, digits, punctuation characters, or symbols
        can appear in an attribute value of this kind. Note in particular that such values cannot
        include whitespace characters. Legal values include <val
        >cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e_content</val>, or <val
        >xml:id</val>, but not <val>grand
          wazoo</val>. Attributes of this kind are sometimes used to associate (by co-reference)
        elements of different types.</p>
      <p
      >Where identifiers are defined externally, for example as part of a database or file system,
        the inability to include whitespace or other special characters in a value may be
        problematic. In other cases, it may also be simply more convenient to supply a short
        sequence of natural language words including spaces as a single value. For these reasons, we
        also provide a datatype <ident
        >teidata.text</ident> which does permit whitespace and indeed
        any other Unicode character. Legal values include <val
        >cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e-content</val>, <val>xml:id</val>, and <val
        >grand wazoo</val>. This
        datatype should be used with care since XML will not normalize whitespace characters within
        it: for example the values <code>n="a  b"</code> (two spaces) and <code
        >n="a   b"</code> (three
        spaces) would be considered distinct. This case should be distinguished from that of an
        attribute permitting multiple values, each of which may be separated by whitespace which
          <emph>will</emph> be normalized (see further <ptr
          target="#TD-datatypes"
        />). </p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.name</ident> are similar to those of type
          <ident
          type="datatype"
        >teidata.word</ident>, but with the additional constraint that they
        must be legal XML identifiers, as defined by the XML 1.0 specification, or successors.
        Hence, they may not begin with digits or punctuation characters. Legal identifiers include
          <val>cholmondeley</val>, <val>été</val>, <val>e_content</val>, or <val
        >xml:id</val>, but
        not <val>grand wazoo</val> or <val
        >1234</val>. Attributes of this kind are typically used to
      represent XML element or attribute names.</p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.xmlName</ident> are similar to those of
      type <ident type="datatype">teidata.name</ident>, but with the
      additional constraint that they must not contain a colon
      character (<mentioned>:</mentioned>, U+003A). Thus attributes of
      this kind are used to represent XML element or attribute names
      that do not have a namespace prefix.</p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.prefix</ident>, such as <att>ident</att>
      of <gi>prefixDef</gi>, are restricted to strings that form legal
      URI prefixes.<note place="bottom">Technically <ref
            target="https://tools.ietf.org/html/rfc3986#section-3.1"
          >the
      specification</ref> permits the 26 uppercase letters
      <mentioned>A-Z</mentioned>; however, since <quote>the canonical
      form is lowercase and documents that specify schemes must do so
      with lowercase letters</quote>, the TEI <ident
            type="datatype"
          >teidata.prefix</ident> datatype does not permit
      uppercase letters.</note> Examples of valid values are
      <val>http</val>, <val>https</val>, <val>tn3270</val>,
      <val>xmlrpc.beep</val>, and <val>view-source</val>.</p>
      <p>Attributes of type <ident
          type="datatype"
        >teidata.enumerated</ident>, such as
          <att>new</att> on <gi>shift</gi> or <att
        >evidence</att> supplied by <ident
          type="class"
        >att.editLike</ident>, have the same definition as <ident
          type="datatype"
        >teidata.word</ident> above, with the added constraint that the word supplied is taken
        from a specific list of possibilities. In each case, the element or class specification
        which includes the definition for the attribute will also contain a list of possible values,
        together with a prose description of their intended significance. This list may be open (in
        which case the list is advisory), or closed (in which case it determines the range of legal
        values). In this latter case, the datatype will not be <ident
          type="datatype"
        >teidata.enumerated</ident>, but an explicit list of the possible values.</p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-4"
        n="Coded value datatypes"
      >
        <xi:include href="../../Specs/teidata.word.xml" />        
        <xi:include href="../../Specs/teidata.text.xml" />
        <xi:include href="../../Specs/teidata.name.xml" />
        <xi:include href="../../Specs/teidata.xmlName.xml" />
        <xi:include href="../../Specs/teidata.prefix.xml" />
        <xi:include href="../../Specs/teidata.enumerated.xml" />
        <xi:include href="../../Specs/teidata.gender.xml" />
        <xi:include href="../../Specs/teidata.sex.xml" />
      </specGrp>
      <p
      >An attribute may, of course, take more than one value of a given type, for example a list
        of pointer values, or a list of words. In the TEI scheme, this information is regarded as a
        property of the <gi
        >datatype</gi> element used to document the attribute in question rather
        than as a distinct <soCalled>datatype</soCalled>, and is provided by the
          <att>minOccurs</att> or <att
        >maxOccurs</att> attribute. See further <ptr
          target="#TD-datatypes"
        />.</p>
      <p
      >In a small number of cases, an attribute may take a value of either one datatype or
        another. These cases are considered as distinct datatypes: <specList>
          <specDesc key="teidata.probCert" />
          <specDesc key="teidata.unboundedCount" />
          <specDesc key="teidata.nullOrName" />
        </specList>
      </p>
      <specGrp
        xmlns:rng="http://relaxng.org/ns/structure/1.0"
        xml:id="DTYPES-5"
        n="Complex datatypes"
      >
        <xi:include href="../../Specs/teidata.probCert.xml" />
        <xi:include href="../../Specs/teidata.unboundedCount.xml" />
        <xi:include href="../../Specs/teidata.nullOrName.xml" />
      </specGrp>
    </div>
  </div>
  <div type="div2" xml:id="STOV">
    <head>The TEI Infrastructure Module</head>
    <p>The <ident
        type="module"
      >tei</ident> module defined by this chapter is a required component
      of any TEI schema. It provides declarations for all datatypes, and initial declarations for
      the attribute classes, model classes, and macros used by other modules in the TEI scheme. Its
      components are listed below in alphabetical order:
      <moduleSpec xml:id="DSTTEI2" ident="tei" type="core">
        <idno type="FPI">TEI Infrastructure</idno>
        <desc
          xml:lang="en"
          versionDate="2018-07-12"
        >Declarations for classes, datatypes, and macros available to all TEI modules</desc>
        <desc
          xml:lang="fr"
          versionDate="2018-07-09"
        >Infrastructure de la TEI</desc>
        <desc
          xml:lang="zh-TW"
          versionDate="2018-07-09"
        >所有TEI模組可用的元素集、資料類型、巨集指令之宣告</desc>
        <desc
          xml:lang="it"
          versionDate="2018-07-09"
        >Dichiarazione di classi, tipi di dati (datatype)e macro disponibili in tutti i moduli TEI</desc>
        <desc
          xml:lang="pt"
          versionDate="2018-07-09"
        >Declaraçoes de classes, tipos de dados, e macros disponíveis em todos os módulos TEI </desc>
        <desc
          xml:lang="ja"
          versionDate="2018-07-09"
        >全TEIモジュールで使用可能なデータ型，クラス，マクロ。</desc>
      </moduleSpec>
    </p>
    <p
    >The order in which declarations are made within the infrastructure module is critical, since
      several class declarations refer to others, which must therefore precede them. Other
      constraints on the order of declarations derive from the way in which the modularity of the
      TEI scheme is implemented in different schema languages. The XML DTD fragment implementing
      this TEI module makes extensive use of <term
      >parameter entities</term> and <term>marked
        sections</term> to effect a kind of conditional construction; the RELAX NG schema fragment
      similarly predeclares a number of patterns with null (<soCalled
      >notAllowed</soCalled>) values.
      These issues are further discussed in chapter <ptr target="#IM" />.</p>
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
@@ -1480,11 +1480,9 @@
     <p>The infrastructure module defined by this chapter also declares a number of
         <term>macros</term>, or shortcut names for frequently occurring parts of other declarations.
       Macros are used in two ways in the TEI scheme: to stand for frequently-encountered content
       models, or parts of content models (<ptr target='#STECST' />); and to stand for attribute
-      datatypes (<ptr
-      target='#DTYPES'
-    />).<!--Macros are implemented
+      datatypes (<ptr target='#DTYPES' />).<!--Macros are implemented
 as patterns in the RELAX NG schema fragments, and as parameter
 entities in the XML DTD fragments.--></p>
     <div type='div3' xml:id='STECST'>
       <head>Standard Content Models</head>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div xmlns='http://www.tei-c.org/ns/1.0' xmlns:xi='http://www.w3.org/2001/XInclude' type='div1' xml:id='ST' n='3'>
  <head>The TEI Infrastructure</head>
  <p>This chapter describes the infrastructure for the encoding scheme defined by these Guidelines.
    It introduces the conceptual framework within which the following chapters are to be understood,
    and the means by which that conceptual framework is implemented. It assumes some familiarity
    with XML and XML schemas (see chapter <ptr target='#SG' />) but is intended to be accessible to
    any user of these Guidelines. Other chapters supply further technical details, in particular
    chapter <ptr target='#TD' /> which describes the XML schema used to express these Guidelines
    themselves, and chapter <ptr target='#USE' /> which combines a discussion of modification and
    conformance issues with a description of the intended behaviour of an ODD processor; these
    chapters should be read by anyone intending to implement a new TEI-based system.</p>
  <p>The TEI encoding scheme consists of a number of <term>modules</term>, each of which declares
    particular XML elements and their attributes. Part of an element's declaration includes its
    assignment to one or more element <term>classes</term>. Another part defines its possible
    content and attributes with reference to these classes. This indirection gives the TEI system
    much of its strength and its flexibility. Elements may be combined more or less freely to form a
      <term>schema</term> appropriate to a particular set of requirements. It is also easy to add
    new elements which reference existing classes or elements to a schema, as it is to exclude some
    of the elements provided by any module included in a schema.</p>
  <p>In principle, a TEI schema may be constructed using any combination of modules. However,
    certain TEI modules are of particular importance, and should always be included in all but
    exceptional circumstances: the module <ident type='module'>tei</ident> described in the present
    chapter is of this kind because it defines classes, macros, and datatypes which are used by all
    other modules. The <ident type='module'>core</ident> module, defined in chapter <ptr
    target='#CO'
  /> contains declarations for elements and attributes which are likely to be needed
    in almost any kind of document, and is therefore recommended for global use. The <ident
    type='module'
  >header</ident> module defined in chapter <ptr target='#HD' /> provides
    declarations for the metadata elements and attributes constituting the TEI header, a component
    which is required for TEI conformance, while the <ident type='module'>textstructure</ident>
    module defined in chapter <ptr target='#DS' /> declares basic structural elements needed for the
    encoding of most book-like objects. Most schemas will therefore need to include these four
    modules.<!--, but are free to mix and match them
with others.--></p>
  <p>The specification for a TEI schema is itself a TEI document, using elements from the module
    described in chapter <ptr target='#TD' />: we refer to such a document informally as an
      <term>ODD</term> document, from the design goal originally formulated for the system: <q>One
      Document Does it all</q>. Stylesheets for maintaining and processing ODD documents are
    maintained by the TEI, and these Guidelines are also maintained as such a document. As further
    discussed in <ptr target='#IM' />, an ODD document can be processed to generate a schema
    expressed using any of the three schema languages currently in wide use: the XML DTD language,
    the ISO RELAX NG language, or the W3C Schema language, as well as to generate documentation such
    as the <title>Guidelines</title> and their associated web site.</p>
  <p>The bulk of this chapter describes the TEI infrastructure module itself. Although it may be
    skipped at a first reading, an understanding of the topics addressed here is essential for
    anyone planning to take full advantage of the TEI customization techniques described in chapter
      <ptr target='#MD' />.</p>
  <p>The chapter begins by briefly characterizing each of the modules available in the TEI scheme.
    Section <ptr target='#STIN' /> describes in general terms the method of constructing a TEI schema
    in a specific schema language such as XML DTD language, RELAX NG, or W3C Schema.</p>
  <p>The next and largest part of the chapter introduces the attribute and element classes used to
    define groups of elements and their characteristics (section <ptr target='#STEC' />).</p>
  <p>Finally, section <ptr target='#STmacros' /> introduces the concept of <term>macros</term>, which
    are used to express some commonly used content models, and lists the <term>datatypes</term> used
    to constrain the range of legal values for TEI attributes (section <ptr target='#DTYPES' />). </p>
  <div type='div2' xml:id='STMA'>
    <head>TEI Modules</head>
    <p>These Guidelines define several hundred elements and attributes for marking up documents of
      any kind. Each definition has the following components: <list rend='simple'>
      <item>a prose description</item>
      <item>a formal declaration, expressed using a special-purpose XML vocabulary defined by
          these Guidelines in combination with elements taken from the ISO schema language RELAX
          NG</item>
      <item>usage examples</item>
    </list></p>
    <p>Each chapter of these Guidelines presents a group of related elements, and also defines a
      corresponding set of declarations, which we call a <term>module</term>. All the definitions
      are collected together in the reference sections provided as an appendix. Formal declarations
      for a given chapter are collected together within the corresponding module. For convenience,
      each element is assigned to a single module, typically for use in some specific application
      area, or to support a particular kind of usage. A module is thus simply a convenient way of
      grouping together a number of associated element declarations. In the simple case, a TEI
      schema is made by combining together a small number of modules, as further described in
      section <ptr target='#STIN' /> below.</p>
    <p>The following table lists the modules defined by the current release of these Guidelines: 
      <table xml:id='tab-mods'>
      <!-- following table generated by P5/Utilities/generate_module_table.xsl at 2024-11-16T16:54:39-05:00 -->
      <!-- based on P5 Version 4.9.0a. Last updated on 9th November 2024, revision 28371d145 -->
      <row role='label'>
        <cell>Module name</cell>
        <cell>Where defined</cell>
        <cell>Formal public identifier</cell>
      </row>
      <row>
        <cell>tei</cell>
        <cell>
          <ptr target='#ST' />
        </cell>
        <cell>TEI Infrastructure</cell>
      </row>
      <row>
        <cell>header</cell>
        <cell>
          <ptr target='#HD' />
        </cell>
        <cell>Common Metadata</cell>
      </row>
      <row>
        <cell>core</cell>
        <cell>
          <ptr target='#CO' />
        </cell>
        <cell>Common Core</cell>
      </row>
      <row>
        <cell>textstructure</cell>
        <cell>
          <ptr target='#DS' />
        </cell>
        <cell>Default Text Structure</cell>
      </row>
      <row>
        <cell>gaiji</cell>
        <cell>
          <ptr target='#WD' />
        </cell>
        <cell>Character and Glyph Documentation</cell>
      </row>
      <row>
        <cell>verse</cell>
        <cell>
          <ptr target='#VE' />
        </cell>
        <cell>Verse</cell>
      </row>
      <row>
        <cell>drama</cell>
        <cell>
          <ptr target='#DR' />
        </cell>
        <cell>Performance Texts</cell>
      </row>
      <row>
        <cell>spoken</cell>
        <cell>
          <ptr target='#TS' />
        </cell>
        <cell>Transcribed Speech</cell>
      </row>
      <row>
        <cell>cmc</cell>
        <cell>
          <ptr target='#CMC' />
        </cell>
        <cell>TEI-CMC</cell>
      </row>
      <row>
        <cell>dictionaries</cell>
        <cell>
          <ptr target='#DI' />
        </cell>
        <cell>Dictionaries</cell>
      </row>
      <row>
        <cell>msdescription</cell>
        <cell>
          <ptr target='#MS' />
        </cell>
        <cell>Manuscript Description</cell>
      </row>
      <row>
        <cell>transcr</cell>
        <cell>
          <ptr target='#PH' />
        </cell>
        <cell>Transcription of Primary Sources</cell>
      </row>
      <row>
        <cell>textcrit</cell>
        <cell>
          <ptr target='#TC' />
        </cell>
        <cell>Text Criticism</cell>
      </row>
      <row>
        <cell>namesdates</cell>
        <cell>
          <ptr target='#ND' />
        </cell>
        <cell>Names, dates, persons and places</cell>
      </row>
      <row>
        <cell>figures</cell>
        <cell>
          <ptr target='#FT' />
        </cell>
        <cell>Tables, Formulæ, Notated Music, Figures</cell>
      </row>
      <row>
        <cell>corpus</cell>
        <cell>
          <ptr target='#CC' />
        </cell>
        <cell>Metadata for Language Corpora</cell>
      </row>
      <row>
        <cell>linking</cell>
        <cell>
          <ptr target='#SA' />
        </cell>
        <cell>Linking, Segmentation, and Alignment</cell>
      </row>
      <row>
        <cell>analysis</cell>
        <cell>
          <ptr target='#AI' />
        </cell>
        <cell>Analysis and Interpretation</cell>
      </row>
      <row>
        <cell>iso-fs</cell>
        <cell>
          <ptr target='#FS' />
        </cell>
        <cell>Feature Structures</cell>
      </row>
      <row>
        <cell>nets</cell>
        <cell>
          <ptr target='#GD' />
        </cell>
        <cell>Graphs, networks, and trees</cell>
      </row>
      <row>
        <cell>certainty</cell>
        <cell>
          <ptr target='#CE' />
        </cell>
        <cell>Certainty and Uncertainty</cell>
      </row>
      <row>
        <cell>tagdocs</cell>
        <cell>
          <ptr target='#TD' />
        </cell>
        <cell>Documentation Elements</cell>
      </row>
    </table>
    </p>
    <p>For each module listed above, the corresponding chapter gives a full description of the
      classes, elements, and macros which it makes available when it is included in a schema. Other
      chapters of these Guidelines explore other aspects of using the TEI scheme.</p>
  </div>
  <div type='div2' xml:id='STIN'>
    <head>Defining a TEI Schema</head>
    <p>To determine that an XML document is valid (as opposed to merely well-formed), its structure
      must be checked against a schema, as discussed in chapter <ptr target='#SG' />. For a valid TEI
      document, this schema must be a conformant TEI schema, as further defined in chapter <ptr
      target='#CF'
    />. Local systems may allow their schema to be implicit, but for interchange
      purposes the schema associated with a document <emph>must</emph> be made explicit. The method
      of doing this recommended by these Guidelines is to provide explicitly or by reference a TEI
      schema specification against which the document may be validated.</p>
    <p>A TEI-conformant schema is a specific combination of TEI modules, possibly also including
      additional declarations that modify the element and attribute declarations contained by each
      module, for example to suppress or rename some elements. The TEI provides an
      application-independent way of specifying a TEI schema by means of the <gi>schemaSpec</gi>
      element defined in chapter <ptr target='#TD' />. The same system may also be used to specify a
      schema which extends the TEI by adding new elements explicitly, or by reference to other XML
      vocabularies. In either case, the specification may be processed to generate a formal schema,
      expressed in a variety of specific schema languages, such as XML DTD language, RELAX NG, or
      W3C Schema. These output schemas can then be used by an XML processor such as a validator or
      editor to validate or otherwise process documents. Further information about the processing of
      a TEI formal specification is given in chapter <ptr target='#USE' />.</p>
    <div type='div3' xml:id='STINsimpleExample'>
      <head>A Simple Customization</head>
      <p>The simplest customization of the TEI scheme combines just the four recommended modules
        mentioned above. In ODD format, this schema specification takes this form: <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='STINsimpleExample-egXML-tv'
        xml:lang='und'
        source='#UND'
      >
        <schemaSpec ident='TEI-minimal' start='TEI'>
          <moduleRef key='tei' />
          <moduleRef key='header' />
          <moduleRef key='core' />
          <moduleRef key='textstructure' />
        </schemaSpec>
      </egXML></p>
      <p>This schema specification contains references to each of four modules, identified by the
          <att>key</att> attribute on the <gi>moduleRef</gi> element. The schema specification
        itself is also given an identifier (<ident>TEI-minimal</ident>). An ODD processor will
        generate an appropriate schema from this set of declarations, expressed using the XML DTD
        language, the ISO RELAX NG language, the W3C Schema language, or in principle any other
        adequately powerful schema language. The resulting schema may then be associated with the
        document instance by one of a number of different mechanisms, as further described in
        chapter <ptr target='#SG' />. The start point (or root element) of document instances to be
        validated against the schema is specified by means of the <att>start</att> attribute.
        Further information about the processing of an ODD specification is given in <ptr target='#IM' />. </p>
    </div>
    <div type='div3' xml:id='STINlargerExample'>
      <head>A Larger Customization</head>
      <p>These Guidelines introduce each of the modules making up the TEI scheme one by one, and
        therefore, for clarity of exposition, each chapter focusses on elements drawn from a single
        module. In reality, of course, the markup of a text will draw on elements taken from many
        different modules, partly because texts are heterogeneous objects, and partly because
        encoders have different goals. Some examples of this heterogeneity include: <list rend='bulleted'>
        <item>a text may be a collection of other texts of different types: for example, an
            anthology of prose, verse, and drama;</item>
        <item>a text may contain other smaller, embedded texts: for example, a poem or song
            included in a prose narrative;</item>
        <item>some sections of a text may be written in one form, and others in a different form:
            for example, a novel where some chapters are in prose, others take the form of
            dictionary entries, and still others the form of scenes in a play; </item>
        <item>an encoded text may include detailed analytic annotation, for example of rhetorical
            or linguistic features; </item>
        <item>an encoded text may combine a literal transcription with a diplomatic edition of the
            same or different sources; </item>
        <item>the description of a text may require additional specialized metadata elements, for
            example when describing manuscript material in detail.</item>
      </list></p>
      <p>The TEI provides mechanisms to support all of these and many other use cases. The
        architecture permits elements and attributes from any combination of modules to co-exist
        within a single schema. Within particular modules, elements and attributes are provided to
        support differing views of the <soCalled>granularity</soCalled> of a text, for example:
          <list rend='bulleted'>
        <item>a definition of a corpus or collection as a series of <gi>TEI</gi> documents,
            sharing a common TEI header (see chapter <ptr target='#CC' />)</item>
        <item>a definition of composite texts which combine optional front- and back-matter with a
            group of collected texts, themselves possibly composite (see section <ptr target='#DSGRP' />)</item>
        <item>an element for the representation of <term>embedded texts</term>, where one
            narrative appears to <soCalled>float</soCalled> within another (see section <ptr target='#DSFLT' />)</item>
      </list></p>
      <p>Subsequent chapters of these Guidelines describe in detail markup constructs appropriate
        for these and many other possible features of interest. The markup constructs can be
        combined as needed for any given set of applications or project.</p>
      <p>For example, a project aiming to produce an ambitious digital edition of a collection of
        manuscript materials, to include detailed metadata about each source, digital images of the
        content, along with a detailed transcription of each source, and a supporting biographical
        and geographical database might need a schema combining several modules, as follows: <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='STINlargerExample-egXML-kg'
        source='#UND'
      >
        <schemaSpec ident='TEI-PROJECT' start='TEI'>
          <moduleRef key='tei' />
          <moduleRef key='header' />
          <moduleRef key='core' />
          <moduleRef key='textstructure' />
          <moduleRef key='msdescription' />
          <!-- manuscript description -->
          <moduleRef key='transcr' />
          <!-- transcription of primary sources -->
          <moduleRef key='figures' />
          <!-- figures and tables -->
          <moduleRef key='namesdates' />
          <!-- names, dates, people, and places -->
        </schemaSpec>
      </egXML></p>
      <p>Alternatively, a simpler schema might be used for a part of such a project: those preparing
        the transcriptions, for example, might need only elements from the <ident type='module'>core</ident>, <ident
        type='module'
      >textstructure</ident>, and <ident
        type='module'
      >transcr</ident> modules, and might therefore prefer to use a simpler schema such as that
        generated by the following: <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='STINlargerExample-egXML-pz'
        xml:lang='und'
        source='#UND'
      >
        <schemaSpec ident='TEI-TRANSCR' start='TEI'>
          <moduleRef key='tei' />
          <moduleRef key='core' />
          <moduleRef key='textstructure' />
          <moduleRef key='transcr' />
        </schemaSpec>
      </egXML>
      </p>
      <p>The TEI architecture also supports more detailed customization beyond the simple selection
        of modules. A schema may suppress elements from a module, suppress some of their attributes,
        change their names, or even add new elements and attributes. Detailed discussion of the kind
        of modification possible in this way is provided in <ptr target='#MD' /> and conformance
        rules relating to their application are discussed in <ptr target='#CF' />. These facilities
        are available for any schema language (though some features may not be available in all
        languages). The ODD language also makes it possible to combine TEI and non-TEI modules into
        a single schema, provided that the non-TEI module is expressed using the RELAX NG schema
        language (see further <ptr target='#ST-aliens' />).</p>
    </div>
  </div>
  <div type='div2' xml:id='STEC'>
    <head>The TEI Class System</head>
    <p>The TEI scheme distinguishes about five hundred different elements. To aid comprehension,
      modularity, and modification, the majority of these elements are formally classified in some
      way. Classes are used to express two distinct kinds of commonality among elements. The
      elements of a class may share some set of attributes, or they may appear in the same locations
      in a content model. A class is known as an <term>attribute class</term> if its members share
      attributes, and as a <term>model class</term> if its members appear in the same locations. In
      either case, an element is said to <term>inherit</term> properties from any classes of which
      it is a member. </p>
    <p>Classes (and therefore elements which are members of those classes) may also inherit
      properties from other classes. For example, supposing that class A is a member (or a
        <term>subclass</term>) of class B, any element which is a member of class A will inherit not
      only the properties defined by class A, but also those defined by class B. In such a
      situation, we also say that class B is a <term>superclass</term> of class A. The properties of
      a superclass are inherited by all members of its subclasses. </p>
    <p>A basic understanding of the classes into which the TEI scheme is organized is strongly
      recommended and is essential for any successful customization of the system.</p>
    <div type='div2' xml:id='STECAT'>
      <head>Attribute Classes</head>
      <p>An attribute class groups together elements which share some set of common attributes.
        Attribute classes are given names composed of the prefix <code>att.</code>, often followed
        by an adjective. For example, the members of the class <ident
        type='class'
      >att.canonical</ident> have in common a <att>key</att> and a <att>ref</att> attribute,
        both of which are inherited from their membership in the class rather than individually
        defined for each element. These attributes are said to be defined by (or inherited from) the
          <ident type='class'>att.canonical</ident> class. If another element were to be added to
        the TEI scheme for which these attributes were considered useful, the simplest way to
        provide them would be to make the new element a member of the <ident
        type='class'
      >att.canonical</ident> class. Note also that this method ensures that the attributes in
        question are always defined in the same way, taking the same default values etc., no matter
        which element they are attached to.</p>
      <p>Some attribute classes are defined within the <ident type='module'>tei</ident>
        infrastructural module and are thus globally available. Other attribute classes are specific
        to particular modules and thus defined in other chapters. Attributes defined by such classes
        will not be available unless the module concerned is included in a schema.</p>
      <p>The attributes provided by an attribute class are those specified by the class itself,
        either directly, or by inheritance from another class. For example, the attribute class
          <ident type='class'>att.pointing.group</ident> provides attributes <att>domains</att> and
          <att>targFunc</att> to all of its members. This class is however a subclass of the <ident
        type='class'
      >att.pointing</ident> class, from which its members also inherit the
        attributes <att>target</att>, <att>targetLang</att> and <att>evaluate</att>. Members of the
        class <ident type='class'>att.pointing</ident> will thus have these three attributes, while
        members of the class <ident type='class'>att.pointing.group</ident> will have all five.</p>
      <p>Note that some modules define superclasses of an existing infrastructural class. For
        example, the global attribute class <ident type='class'>att.divLike</ident> makes attributes
          <att>org</att> and <att>sample</att> available, while the <ident
        type='class'
      >att.metrical</ident> class, which is specific to the <ident type='module'>verse</ident>
        module, provides attributes <att>met</att>, <att>real</att>, and <att>rhyme</att>. Because
          <ident type='class'>att.metrical</ident> is defined as a superclass of <ident
        type='class'
      >att.divLike</ident>, all five of these attributes are available to elements; the
        declaration for <ident type='class'>att.metrical</ident> adds its three attributes to the
        three already defined by <ident type='class'>att.divLike</ident> when the <ident
        type='module'
      >verse</ident> module is included in a schema. If, however, this module is
        not included in a schema, then the <ident type='class'>att.divLike</ident> class supplies
        only the two attributes first mentioned.</p>
      <p>Attributes specific to particular modules are documented along with the relevant module
        rather than in the present chapter. One particular attribute class, known as <ident
        type='class'
      >att.global</ident>, is common to all modules, and is therefore described in
        some detail in the next section. A full list of all attribute classes is given in <ptr
        target='#REF-CLASSES-ATTS'
      /> below. </p>
      <div type='div2' xml:id='STGA'>
        <head>Global Attributes</head>
        <p>The following attributes are defined in the infrastructure module for every TEI element. <specList>
          <specDesc
            key='att.global'
            atts='xml:id n xml:lang rend style               rendition xml:base xml:space               source cert resp                '
          />
        </specList>
        </p>
        <p>Some of these attributes (specifically <att>xml:id</att>, <att>n</att>, <att>xml:lang</att>, 
          <att>xml:base</att> and <att>xml:space</att>) are provided by the <ident
          type='class'
        >att.global</ident> attribute class itself.
          The others are provided by one its subclasses <ident type='class'>att.global.rendition</ident>,
          <ident type='class'>att.global.responsibility</ident>, or <ident type='class'>att.global.source</ident>.
          Their usage is discussed in the following subsections.</p>
        <p>Several other globally-available
            attributes are defined by other subclasses of the <ident type='class'>att.global</ident> class. These 
          are provided by other modules, and are therefore discussed in the chapter discussing that module. 
          A brief summary table is provided in section <ptr target='#STGAothers' /> below.</p>
        <div xml:id='STGAid'>
          <head>Element Identifiers and Labels</head>
          <p>The value supplied for the <att>xml:id</att> attribute must be a legal
              <term>name</term>, as defined in the World Wide Web Consortium's <ref
            target='https://www.w3.org/TR/REC-xml/'
          >XML Recommendation</ref>. This means that it
            must begin with a letter, or the underscore character (<q>_</q>), and contain no
            characters other than letters, digits, hyphens, underscores, full stops, and certain
            combining and extension characters.<note place='bottom'>The colon is also by default a
              valid name character; however, it has a specific purpose in XML (to indicate namespace
              prefixes), and may not therefore be used in any other way within a name.</note></p>
          <p>In XML names (and thus the values of <att>xml:id</att> in an XML TEI document)
            uppercase and lowercase letters are distinguished, and thus
              <mentioned>partTime</mentioned> and <mentioned>parttime</mentioned> are two distinctly
            different names, and could (though perhaps unwisely) be used to denote two different
            element occurrences.</p>
          <p>If two elements are given the same identifier, a validating XML parser will signal a
            syntax error. The following example, therefore, is <emph>not</emph> valid: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAid-egXML-pb'
            source='#STGA-eg-4'
            valid='false'
          >
&lt;p xml:id="PAGE1"&gt;&lt;q&gt;What's it going to be then, eh?&lt;/q&gt;&lt;/p&gt; 
&lt;p xml:id="PAGE1"&gt;There was me, that is Alex, and my three droogs, that is Pete,
Georgie, and Dim, ... &lt;/p&gt;</egXML>
          </p>
          <p>For a discussion of methods of providing unique identifiers for elements, see section
              <ptr target='#CORS2' />.</p>
          <p>The <att>n</att> attribute also provides an identifying name or number for an element,
            but in this case the information need not be a legal <att>xml:id</att> value. Its value
            may be any string of characters; typically it is a number or other similar enumerator or
            label. For example, the numbers given to the items of a numbered list may be recorded
            with the <att>n</att> attribute; this would make it possible to record errors in the
            numeration of the original, as in this list of chapters, transcribed from a faulty
            original in which the number 10 is used twice, and 11 is omitted: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAid-egXML-kz'
          >
            <list rend='numbered'>
              <item n='1'>About These Guidelines</item>
              <item n='2'>A Gentle Introduction to XML</item>
              <item n='9'>Verse</item>
              <item n='10'>Drama</item>
              <item n='10'>Spoken Materials </item>
              <item n='12'>Dictionaries</item>
            </list>
          </egXML> The <att>n</att> attribute may also be used to record non-unique names
            associated with elements in a text, possibly together with a unique identifier as in the
            following example: <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAid-egXML-xf' source='#UND'>
            <div type='book' n='one' xml:id='TXT0101'>
              <!-- ... -->
              <div type='stanza' n='xlii'>
                <!-- ... -->
              </div>
            </div>
          </egXML>
          </p>
          <p>As noted above there is no requirement to record a value for either the
              <att>xml:id</att> or the <att>n</att> attribute. Any XML processor can identify the
            sequential position of one element within another in an XML document without any
            additional tagging. An encoding in which each line of a long poem is explicitly labelled
            with its numerical sequence such as the following <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAid-egXML-tg'
            xml:lang='und'
            source='#UND'
          >
            <l n='1'>
              <!-- ... -->
            </l>
            <l n='2'>
              <!-- ... -->
            </l>
            <l n='3'>
              <!-- ... -->
            </l>
            <!-- ... -->
            <l n='100'>
              <!-- ... -->
            </l>
          </egXML> is therefore probably redundant.</p>
        </div>
        <div xml:id='STGAla'>
          <head>Language Indicators</head>
          <p>The <att>xml:lang</att> attribute indicates the natural language and writing system
            applicable to the content of a given element. If it is not specified, the value is
            inherited from that of the immediately enclosing element. As a rule, therefore, it is
            simplest to specify the base language of the text on the <gi>TEI</gi> element, and allow
            most elements to take the default value for <att>xml:lang</att>; the language of an
            element then need be explicitly specified only for elements in languages other than the
            base language. For this reason, it is recommended practice to supply a default value for
            the <att>xml:lang</att> attribute, either on the <gi>TEI</gi> root element, or on both
            the <gi>teiHeader</gi> and the <gi>text</gi> element. The latter is appropriate in the
            not uncommon case where the text element in a TEI document uses a different default
            language from that of the TEI header attached to it. Other language shifts in the source
            should be explicitly identified by use of the <att>xml:lang</att> attribute on an
            element at an appropriate level wherever possible. </p>
          <p>In the following example schematic, an English language TEI header is attached to an
            English language text: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-eq'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI xml:lang='en'>
              <teiHeader>
                <!-- ... -->
              </teiHeader>
              <text>
                <!-- ... -->
              </text>
            </TEI>
          </egXML>
          </p>
          <p>The same effect would be obtained by specifying the default language for both header
            and text: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-sr'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI>
              <teiHeader xml:lang='en'>
                <!-- ... -->
              </teiHeader>
              <text xml:lang='en'>
                <!-- ... -->
              </text>
            </TEI>
          </egXML>
          </p>
          <p>The latter approach is necessary in the case where the two differ: for example, where
            an English language header is applied to a French text: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-nh'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI>
              <teiHeader xml:lang='en'>
                <!-- ... -->
              </teiHeader>
              <text xml:lang='fr'>
                <!-- ... -->
              </text>
            </TEI>
          </egXML>
          </p>
          <p>The same principle applies at any hierarchic level. In the following example, the
            default language of the text is French, but one section of it is in German: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-uf'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI>
              <teiHeader xml:lang='en'>
                <!-- ... -->
              </teiHeader>
              <text xml:lang='fr'>
                <body>
                  <div>
                    <!-- chapter one is in French -->
                  </div>
                  <div xml:lang='de'>
                    <!-- chapter two is in German -->
                  </div>
                  <div>
                    <!-- chapter three is French -->
                  </div>
                  <!-- ... -->
                </body>
              </text>
            </TEI>
          </egXML>
          </p>
          <p>Similarly, in the following example the <att>xml:lang</att> attribute on the
              <gi>term</gi> element allows us to record the fact that the technical terms used are
            Latin rather than English; no <att>xml:lang</att> attribute is needed on the <gi>q</gi>
            element, by contrast, because it is in the same language as its parent. <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-qi'
            source='#STGA-eg-10'
          >
            <p xml:lang='en'>The
                constitution declares <q>that no bill of attainder or <term xml:lang='la'>ex post
                    facto</term> law shall be passed.</q> ...</p>
          </egXML>
          </p>
          <p>Note that in cases where it is advisable or necessary to identify the language of the
            text that is pointed at, the (non-global) attribute <att>targetLang</att> should be
            used, for example in <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAla-egXML-kd' source='#UND'>
            <ptr target='../rêve_CA.xml' targetLang='fr' />
          </egXML> the pointer references text written in French.</p>
          <p>The values used for the <att>xml:lang</att> and <att>targetLang</att> attributes must
            be constructed in a particular way, using values from standard lists. See further <ptr
            target='#CHSH'
          />.</p>
          <p>Additional information about a particular language may be supplied in the
              <gi>language</gi> element within the header (see section <ptr target='#HD41' />).</p>
        </div>
        <div xml:id='STGAre'>
          <head>Rendition Indicators</head>
          <p>The <att>rend</att>, <att>rendition</att>, and <att>style</att> attributes are all used
            to give information about the physical presentation of the text in the source. In the
            following example, <att>rend</att> is used to indicate that both the emphasized word and
            the proper name are printed in italics: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAre-egXML-ll'
            source='#STGA-eg-11'
          >
            <p> ... Their motives <emph rend='italics'>might</emph> be pure
                and pious; but he was equally alarmed by his knowledge of the ambitious <name
              rend='italics'
            >Bohemond</name>, and his ignorance of the Transalpine chiefs:
                ...</p>
          </egXML> The same effect might be achieved using the <att>style</att>
            attribute, as follows: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAre-egXML-pn'
            source='#STGA-eg-11'
          >
            <p> ... Their motives <emph
              style='font-style: italic'
            >might</emph> be pure and pious; but he was equally alarmed by his knowledge of
                the ambitious <name style='font-style: italic'>Bohemond</name>, and his ignorance of
                the Transalpine chiefs: ...</p>
          </egXML> If all or most <gi>emph</gi> and
              <gi>name</gi> elements are rendered in the text by italics, it will be more convenient
            to register that fact in the TEI header once and for all (using the <gi>rendition</gi>
            element discussed below) and specify a <att>rend</att> or <att>style</att> value only
            for any elements which deviate from the stated rendition. </p>
          <p>The main difference between <att>rend</att> attribute and <att>style</att> is that the
            value used for the former may contain one or more tokens from any vocabulary devised by
            the encoder, separated by space characters, whereas the value used for the latter must
            be a single string taken from a formally-defined style definition language such as CSS.
            The <att>rend</att> attribute values are sequence-indeterminate set of
            whitespace-separated tokens, whereas <att>style</att> values allow whitespace and
            sequence relationships as part of the formally-defined style definition language.</p>
          <p>The <gi>rendition</gi> element defined in <ptr target='#HD57' /> may be used to hold
            repeatedly-used format descriptions. A <gi>rendition</gi> element can then be associated
            with any element, either by default, or by means of the global <att>rendition</att>
            attribute. For example: <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAre-egXML-xs'>
            <tagsDecl>
              <!-- define italic style using CSS, selecting it as default for emph and hi elements -->
              <rendition xml:id='IT' scheme='css' selector='emph, hi'>font-style: italic;</rendition>
              <!-- define a serif font family, selecting it as default for the text element -->
              <rendition xml:id='FontRoman' scheme='css' selector='text'>font-family: serif;</rendition>
            </tagsDecl>
            <!-- ... -->
            <text>
              <body>
                <div>
                  <p rendition='#IT'>
                    <!-- this paragraph uses the seriffed font, but is in italic-->
                  </p>
                  <p>
                    <!-- this paragraph uses the seriffed font, but is not in italic -->
                  </p>
                </div>
              </body>
            </text>
          </egXML>
          </p>
          <p>The <att>rendition</att> attribute always points to one or more <gi>rendition</gi>
            elements, each of which defines some aspect of the rendering or appearance of the text
            in its original form. These details may most conveniently be described using a formal
            style definition language, such as CSS (<ptr target='#CSS1' />) or XSL-FO (<ptr
            target='#XSL11'
          />); in some other formal language developed for a specific project; or
            even informally in running prose. Although languages such as CSS and XSL-FO are
            generally used to describe document output to screen or print, they nonetheless provide
            formal and precise mechanisms for describing the appearance of source documents,
            especially print documents, but also many aspects of manuscript documents. For example,
            both CSS and XSL-FO provide mechanisms for describing typefaces, weight, and styles;
            character and line spacing; and so on.</p>
          <p>As noted above, the <att>style</att> attribute is provided for encoders wishing to
            describe the appearance of individual source elements using a language such as CSS
            directly rather than by reference to a <gi>rendition</gi> element. Its value may be any
            expression in the chosen formal style definition language. </p>
          <p>Formal definition languages such as CSS typically identity a series of
              <term>properties</term> (such as font-style or margin-left) for which
              <term>values</term> are specified. A sequence of such property-value pairs makes up a
            stylesheet. The TEI uses such languages simply to describe the appearance of a source
            document, rather than to control how it should be formatted. </p>
          <p>In the TEI scheme, it is possible to supply information about the appearance of
            elements within a source document in the following distinct ways: <list rend='numbered'>
            <item>One or more properties may be specified as the
            default for a set of elements (based on an external
            scheme, by default CSS), using <gi>rendition</gi> elements
            and their <att>selector</att> attributes;</item>
            <item>One or more properties may be specified for individual element occurrences,
                using the <att>rend</att> attribute with any convenient set of one or more
                sequence-indeterminate tokens; </item>
            <item>One or more properties may be specified for individual element occurrences,
                using the <att>rendition</att> attribute to point to <gi>rendition</gi> elements; </item>
            <item>One or more properties may be supplied explicitly for individual element
                occurrences, using the <att>style</att> attribute. </item>
          </list>
          </p>
          <p>If the same property is specified in more than one of the above ways, the one with the
            highest number in the list above is understood to be applicable. The resulting
            properties from each way are then combined to provide the full set of property-value
            pairs applicable to the given element, and (by default) to all of its children. </p>
          <p>For simplicity of processing, the same formal style definition should be used
            throughout; however, the architecture does permit this to be varied, by using the
              <att>scheme</att> attribute to indicate a different language for one or more
              <gi>rendition</gi> elements. Care should be taken to ensure that such values can be
            meaningfully combined. Similar considerations apply to the use of the <att>rend</att>
            attribute, if this is used in combination with either <att>rendition</att> or
              <att>style</att>. </p>
          <p>Note that these TEI attributes always describe the rendition or appearance of the
            source document, <emph>not</emph> intended output renditions, although often the two may
            be closely related. </p>
        </div>

        <div xml:id='STGAso'>
          <head>Sources, certainty, and responsibility</head>
          <p>The <att>source</att> attribute is used to indicate the source of an element and its content, for example 
            by pointing to a bibliographic citation for a quotation to indicate the source from which it derives.  The target of the
            pointer may be an entry in a bibliographic list of some kind, or a pointer to a digital version of the source itself. </p>

          <p>As with other TEI pointers, the value of this attribute
            is expressed as any form of URI, for example an absolute
            URL, a relative URL, or a private scheme URI that is
            expanded to a relative or absolute URL as documented in a
            <gi>prefixDef</gi>. In the following typical example a
            relative <soCalled>bare name</soCalled> URL value is used
            to point to a <gi>bibl</gi> elsewhere in the bibliography
            of the document which contains a bibliographic source for
            the quotation itself:
              <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-yt'>
            <p>
              <!-- ... -->
              <quote source='#chicago-15_ed'>Grammatical theories 
                    are in flux, and the more we learn, the less we 
                    seem to know.</quote>
              <!-- ... -->
            </p>
            <!-- ... -->
            <bibl xml:id='chicago-15_ed'><title level='m'>The Chicago Manual of Style</title>, 
                  <edition>15th edition</edition>. 
                  <pubPlace>Chicago</pubPlace>: 
                  <publisher>University of Chicago Press</publisher> 
                  (<date>2003</date>), 
                  <biblScope unit='page'>p.147</biblScope>.
                </bibl>
          </egXML></p>
          <p>
                Alternatively, the quotation might be directly linked to the online edition of this source using a full URI :            
                <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-vc'>
            <p>
              <!-- ... -->
              <quote source='http://www.chicagomanualofstyle.org/15/ch05/ch05_sec002.html'>Grammatical theories 
                      are in flux, and the more we learn, the less we 
                      seem to know.</quote>
              <!-- ... -->
            </p>
          </egXML>
              <!-- sadly there's a paywall here but the URI is valid -->
              </p>
          <p>The <att>source</att> attribute is
            also used on schema documentation elements such as <gi>schemaSpec</gi> or <gi>elementRef</gi> to indicate
            the location from which declarations for the components being defined may 
            be obtained by an ODD processor. For example, a customization wishing to include the <gi
          >p</gi> element specifically as it was in version 2.0.1 of TEI P5 would indicate the source for this on an <gi
          >elementRef</gi> element like
            the following:
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-qw' source='#UND'>
            <elementRef key='p' source='tei:2.0.1' />
          </egXML>
            Here the value of the <att>source</att> attribute is provided using  
            private URI syntax, using a short cut predefined for the TEI Guidelines. More generally, an ODD customization can
            point to a URI from which a compiled version of any ODD can be downloaded. The above shortcut is equivalent to
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-bt' source='#UND'>
            <elementRef key='p' source='http://www.tei-c.org/Vault/P5/2.0.1/xml/tei/odd/p5subset.xml' />
          </egXML>  
            Elements such as <gi>moduleRef</gi> or <gi>elementRef</gi> can use the <att
          >source</att> attribute in this way to
            point to any previously compiled  set of TEI ODD specifications which are to be included in a schema,  as further 
            discussed in section <ptr target='#TDbuild' />       </p>

          <p>The <att>cert</att> attribute provides a method of indicating the encoder's certainty 
           concerning an intervention or interpretation represented by the markup. It is typically used where
           the encoder wishes to supply one or more possible corrections to a text, indicating the
           certainty they wish to attach to each, as in the following example:
       
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-zx' source='#pythonBrian'>
              Blessed are the <choice>
            <sic>cheesemakers</sic>
            <corr cert='high'>peacemakers</corr>
            <corr cert='low'>placemakers</corr>
          </choice>: 
for they shall be called the children of God.</egXML>
          The <att>cert</att> attribute will usually, as here, characterize the degree of certainty simply as <val
          >high</val>, <val>medium</val> or <val>low</val>. 
            In situations where a more detailed or nuanced indication is required, it can instead supply a probability value between <val
          >0</val> (minimal
            probability) and <val
          >1</val> (maximal probability). Other more sophisticated mechanisms are discussed in chapter <ptr
            target='#CE'
          />.
          </p>
          <p>The <att
          >resp</att> attribute is used to indicate the person or organization considered responsible  for some aspects
            of the information encoded by an element. For example, the preceding example might be revised as follows to indicate the editors responsible
            for the two corrections:
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-at' source='#pythonBrian'>
            ... <corr cert='high' resp='#ed1'>peacemakers</corr>
              <corr cert='low' resp='#ed2'>placemakers</corr>...</egXML>
            When a more detailed or nuanced representation of responsibility is required, it is recommended that the element
            indicated by the <att>resp</att> attribute should not be a generic agent (for example a <gi
          >person</gi> or <gi>org</gi>) 
            but a more precise element such as <gi>respStmt</gi>, <gi>author</gi>, or <gi
          >editor</gi> which can document the 
            exact role played by the agent. In the following example, we indicate that the correction of <val
          >n</val> to <val>u</val>
            was made by a particular named transcriber:
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-xh' source='#TAYLOR'>
            <!-- in the <text> ... -->
            <lg>
              <!-- ... -->
              <l>Punkes, Panders, baſe extortionizing 
                  sla<choice>
                <sic>n</sic>
                <corr resp='#JENSJ'>u</corr>
              </choice>es,</l>
              <!-- ... -->
            </lg>
            <!-- in the <teiHeader> ... -->
            <!-- ... -->
            <respStmt xml:id='JENSJ'>
              <resp>Transcriber</resp>
              <name>Janelle Jenstad</name>
            </respStmt>
          </egXML>
            Pointing to multiple <gi
          >respStmt</gi>s allows the encoder to specify clearly each of the roles played in part of a TEI file (creating, transcribing, encoding, editing, proofing etc.). 
           If appropriate, the <gi>name</gi> element inside a <gi
          >respStmt</gi> may also be associated with a more detailed <gi>person</gi>
            or <gi>org</gi> element using methods discussed in chapter <ptr target='#ND' />.</p>
        </div>

        <div xml:id='STGAba'>
          <head>Evaluation of Links</head>
          <p>Several TEI elements carry attributes whose values are defined as <code>anyURI</code>,
            meaning that such attributes supply a link or pointer, typically expressed as a URL.
            Like other XML applications, the TEI allows use of a special attribute to set the
            context within which relative URLs are to be evaluated. The global attribute
              <att>xml:base</att> is defined as part of the XML specification and belongs to the XML
            namespace rather than the TEI namespace. We do not describe it in detail here: reference
            information about <att>xml:base</att> is provided by <ptr target='#XMLBASE' />
          </p>
          <p>In essence <att>xml:base</att> is used to set a context for all relative URLs within
            the scope of the element on which it is specified. For example: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAba-egXML-fd'
            source='#UND'
          >
            <body>
              <div xml:base='http://www.example.org/somewhere.xml'>
                <p>
                  <!--... -->
                  <ptr target='elsewhere.xml' />
                  <!--... -->
                </p>
              </div>
              <div>
                <p>
                  <!--... -->
                  <ptr target='elsewhere.xml' />
                  <!--... -->
                </p>
              </div>
            </body>
          </egXML>The first <gi>ptr</gi> element here is within the scope of a
              <gi>div</gi> which supplies a value for <att>xml:base</att>; its target is therefore
            to be found at <code>http://www.example.org/elsewhere.xml</code>. The second
              <gi>ptr</gi>, however, is within the scope of a <gi>div</gi> which does not change the
            default context, and its target is therefore a document in the same directory as the current
            document. </p>
          <p>The <att>xml:base</att> attribute is intended to enable the stable resolution of
            relative URIs in a document after that document's context may have changed (for example as a
            result of being embedded in another document via XInclude). Setting the <att>xml:base</att>
            simply as a way to allow encoders to write shorter URIs is not recommended. In
            particular, <att>xml:base</att> may cause ambiguity as to the referent of same-document
            references in the form <code>#id</code> (where <code>id</code> is an <att>xml:id</att>).
            <ref target='https://tools.ietf.org/html/rfc3986#section-4.4'>RFC 3986</ref> states that
            URIs of this type should not result in the loading of a different document. The RFC
            therefore assumes that such references are internal to the document in which they are located. 
            Using <att>xml:base</att> to denote arbitrary external bases while also using same-document 
            references may mean that software agents deal with these links in unexpected and
            inconsistent ways. Further discussion of this attribute and its effect on TEI linking methods 
            is provided in chapter <ptr target='#SA' />. </p>
        </div>
        <div xml:id='STGAxs'>
          <head>XML Whitespace</head>
          <p>The global attribute <att>xml:space</att> provides a mechanism for indicating to
            systems processing an XML file how they should treat whitespace, that is, any sequences
            of consecutive tab (#x09), space (#x20), carriage return (#x0D) or linefeed (#x0A)
            characters. Like <att>xml:id</att> this attribute is defined as part of the XML
            specification and belongs to the XML namespace rather than the TEI namespace. Complete
            information about this attribute is provided by <ref
            target='https://www.w3.org/TR/REC-xml/#sec-white-space'
          >section 2.10 of the XML
              Specification</ref>; here we provide a summary of how its use affects users of the TEI
            scheme.</p>
          <p>The <att>xml:space</att> attribute has only two permitted values: <val>preserve</val>
            and <val>default</val>. The first indicates that whitespace in a text node—every
            carriage return, every tab, etc.—should be maintained as is when the document is
            processed. The second (which is implied when the attribute is not supplied), indicates
            that whitespace should be handled <soCalled>as appropriate</soCalled>. Exactly what is
            deemed appropriate is left unspecified by the XML Recommendation. </p>
          <p>These Guidelines assume one of two different ways of processing whitespace will apply
            in a given case, depending on an element's content model. For an element that can
            contain only other elements with no intervening non-whitespace characters, whitespace is
            considered to have no semantic significance, and should therefore be discarded by a
            processor. For example, in a <gi>choice</gi> element, such as <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAxs-egXML-yq'
          >
            <choice>
              <sic>1724</sic>
              <corr>1728</corr>
            </choice>
          </egXML> since non-whitespace text is not permitted between the <gi>choice</gi>
            start-tag and the <gi>sic</gi> tags or between the <gi>sic</gi> and <gi>corr</gi> tags,
            any whitespace found there has no significance and can be ignored completely by a
            processor.</p>
          <p>Similarly, the <gi>address</gi> element has a content model containing only elements:
            any punctuation or whitespace required between the lines of an address must therefore be
            supplied by the processor, as any whitespace present in the input document will be
            ignored. </p>
          <p>Elements with content models of this type are comparatively unusual in the TEI: a list
            of them is provided in the TEI release file <ident
            type='file'
          >stripspace.xsl.model</ident>, formatted there for use as an <gi>xsl:strip-space</gi>
            command for XSL stylesheets.</p>
          <p>Most TEI elements permit what is known as mixed-content: that is, they can contain both
            text and other elements. Here the assumption of these Guidelines is that whitespace will
            be normalized. This means that all space, carriage return, linefeed, and tab characters
            are converted into spaces, all consecutive spaces are then deleted and replaced by one
            space, and then space immediately after a start-tag or immediately before an end-tag is
            deleted. The result is that this encoding, <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAxs-egXML-co'
          >
            <persName>
                <forename>Edward</forename>
                <forename>George</forename>
                <surname type='linked'>Bulwer-Lytton</surname>, <roleName>Baron Lytton of
                    <placeName>Knebworth</placeName>
                </roleName>
              </persName>
          </egXML> would be rendered as <q>Edward George Bulwer-Lytton, Baron Lytton of
              Knebworth</q>. The space before his name has been removed, a space is included between
            his forenames, the comma is preserved, and the newlines within his name have all been
            removed. </p>
          <!--
<p>The <gi>persName</gi> element is a mixed-content element; punctuation
such as the
comma in the above example lies outside any of the child elements. The
<gi>address</gi> element, on the other hand, is like <gi>list</gi> and
<gi>choice</gi>, a
structured element. (These three are included in stripspace.xsl.model.) No
punctuation is allowed outside the elements within <gi>address</gi>, and
the
presumed processing behavior is that any space between its components will
get removed. An application processing an <gi>address</gi> element is then
responsible for adding any necessary space or punctuation between the
components of the address. Treating a structured element as a
mixed-content
one, or vice versa, should be done with care. </p>
-->
          <p>If the default treatment described above is not appropriate for a mixed content
            element, the processing required may be described in the <gi>encodingDesc</gi> element
            of the TEI header, but generic XML processing tools may not take note of this. </p>
          <p>Alternatively, the <att>xml:space</att> attribute may be supplied with a value of
              <val>preserve</val> in order to indicate that every space, tab, carriage return and
            linefeed character found within that element in the document being processed is
            significant. Typically, the result of that processing will be to retain the whitespace
            characters in the output. Thus if the above example began <tag>persName
              xml:space="preserve"</tag>, the resulting text would most likely be rendered over five
            lines, indented, and with a blank line following. </p>
          <p>The <code>xml:space="preserve"</code> attribute is rarely used in TEI documents because
            such layout features are generally captured with less risk and more precision by using
            native TEI elements such as <gi>lb</gi> or <gi>space</gi>, or by using the renditional
            attributes described in section <ptr target='#STGAre' />.</p>
        </div>
        <div xml:id='STGAothers'>
          <head>Other Globally Available Attributes</head>
          <p>The following table lists for convenience other potentially available global attributes.
           The table specifies the name of the attribute class providing the attributes concerned, the module which must
           be included in a schema if the attributes are to be made available, and the section of these Guidelines
           where the class is discussed.
           <table xml:id='STGAothers-table-te'>
            <row role='label'>
              <cell>class name</cell>
              <cell>module name</cell>
              <cell>see further</cell>
            </row>
            <row>
              <cell>att.global.linking</cell>
              <cell>linking</cell>
              <cell>
                <ptr target='#SA' />
              </cell>
            </row>
            <row>
              <cell>att.global.analytic</cell>
              <cell>analysis</cell>
              <cell>
                <ptr target='#AI' />
              </cell>
            </row>
            <row>
              <cell>att.global.facs</cell>
              <cell>transcr</cell>
              <cell>
                <ptr target='#PHFAX' />
              </cell>
            </row>
            <row>
              <cell>att.global.change</cell>
              <cell>transcr</cell>
              <cell>
                <ptr target='#PH-changes' />
              </cell>
            </row>
          </table>
         </p>
          <specGrp xml:id='DSTECAT' n='Attribute classes'>
            <!--
                This specification group should contain all the
                attribute class specifications that are part of the
                "tei" module.

                The only true requirement is that the specification of
                a class (call it B) that is a member of another class
                (call it A) must be specified _after_ the class of
                which it is a member. That is, A must come before B.

                But we would like the list to be as readable as
                possible. Thus we specify the classes that are NOT
                members of another class first, in set 1. Then, in set
                2, we specify those classes that are a member of a
                class in set 1. Then, in set 3, we specify those that
                are a member of a class in set 2. (We have not needed
                a set 4 yet, but might someday.)

                Within each set classes are specified in alpahabetic
                order.
            -->

            <!-- set 1: those attr classes that are not members of another attr class -->
            <xi:include href='../../Specs/att.anchoring.xml' />

            <xi:include href='../../Specs/att.ascribed.xml' />
            <xi:include href='../../Specs/att.breaking.xml' />
            <xi:include href='../../Specs/att.cReferencing.xml' />
            <xi:include href='../../Specs/att.canonical.xml' />
            <xi:include href='../../Specs/att.citing.xml' />
            <xi:include href='../../Specs/att.cmc.xml' />
            <xi:include href='../../Specs/att.datable.custom.xml' />
            <xi:include href='../../Specs/att.datable.w3c.xml' />
            <xi:include href='../../Specs/att.datcat.xml' />
            <xi:include href='../../Specs/att.declarable.xml' />
            <xi:include href='../../Specs/att.declaring.xml' />
            <xi:include href='../../Specs/att.docStatus.xml' />
            <xi:include href='../../Specs/att.duration.w3c.xml' />
            <xi:include href='../../Specs/att.editLike.xml' />
            <xi:include href='../../Specs/att.edition.xml' />
            <xi:include href='../../Specs/att.fragmentable.xml' />
            <xi:include href='../../Specs/att.global.rendition.xml' />
            <xi:include href='../../Specs/att.global.responsibility.xml' />
            <xi:include href='../../Specs/att.global.source.xml' />
            <xi:include href='../../Specs/att.indentation.xml' />
            <xi:include href='../../Specs/att.internetMedia.xml' />
            <xi:include href='../../Specs/att.interpLike.xml' />
            <xi:include href='../../Specs/att.measurement.xml' />
            <xi:include href='../../Specs/att.milestoneUnit.xml' />
            <xi:include href='../../Specs/att.notated.xml' />
            <xi:include href='../../Specs/att.placement.xml' />
            <xi:include href='../../Specs/att.pointing.xml' />
            <xi:include href='../../Specs/att.ranging.xml' />
            <xi:include href='../../Specs/att.resourced.xml' />
            <xi:include href='../../Specs/att.scope.xml' />
            <xi:include href='../../Specs/att.scoping.xml' />
            <xi:include href='../../Specs/att.sortable.xml' />
            <xi:include href='../../Specs/att.spanning.xml' />
            <xi:include href='../../Specs/att.styleDef.xml' />
            <xi:include href='../../Specs/att.tableDecoration.xml' />
            <xi:include href='../../Specs/att.typed.xml' />
            <xi:include href='../../Specs/att.written.xml' />
            <!-- set 2: attr classes that are a member of a class that is not itself
                 a member of another attr class, and thus is listed above -->
            <xi:include href='../../Specs/att.ascribed.directed.xml' />
            <xi:include href='../../Specs/att.datable.xml' />
            <xi:include href='../../Specs/att.dimensions.xml' />
            <xi:include href='../../Specs/att.divLike.xml' />
            <xi:include href='../../Specs/att.duration.xml' />
            <xi:include href='../../Specs/att.global.xml' />
            <xi:include href='../../Specs/att.handFeatures.xml' />
            <xi:include href='../../Specs/att.media.xml' />
            <xi:include href='../../Specs/att.naming.xml' />
            <xi:include href='../../Specs/att.pointing.group.xml' />
            <xi:include href='../../Specs/att.segLike.xml' />
            <xi:include href='../../Specs/att.transcriptional.xml' />
            <!-- set 3: attr classes that are a member of a class in set 2 -->
            <xi:include href='../../Specs/att.damaged.xml' />
            <xi:include href='../../Specs/att.timed.xml' />
          </specGrp>
        </div>
      </div>
    </div>
    <div type='div2' xml:id='STECCM'>
      <head>Model Classes</head>
      <p>As noted above, the members of a given TEI model class share the property that they can all
        appear in the same location within a document. Wherever possible, the content model of a TEI
        element is expressed not directly in terms of specific elements, but indirectly in terms of
        particular model classes. This makes content models simpler and more consistent; it also
        makes them much easier to understand and to modify.</p>
      <p>Like attribute classes, model classes may have subclasses or superclasses. Just as elements
        inherit from a class the ability to appear in certain locations of a document (wherever the
        class can appear), so all members of a subclass inherit the ability to appear wherever any
        superclass can appear. To some extent, the class system thus provides a way of reducing the
        whole TEI galaxy of elements into a tidy hierarchy. This is however not entirely the
        case.</p>
      <p>In fact, the nature of a given class of elements can be considered along two dimensions: as
        noted, it defines a set of places where the class members are permitted within the document
        hierarchy; it also implies a semantic grouping of some kind. For example, the very large
        class of elements which can appear within a paragraph comprises a number of other classes,
        all of which have the same structural property, but which differ in their field of
        application. Some are related to highlighting, while others relate to names or places, and
        so on. In some cases, the <soCalled>set of places where class members are
          permitted</soCalled> is very constrained: it may just be within one specific element, or
        one class of element, for example. In other cases, elements may be permitted to appear in
        very many places, or in more than one such set of places.</p>
      <p>These factors are reflected in the way that model classes are named. If a model class has a
        name containing <val>part</val>, such as <ident type='class'>model.divPart</ident> or <ident
        type='class'
      >model.biblPart</ident> then it is primarily defined in terms of its
        structural location. For example, those elements (or classes of element) which appear as
        content of a <gi>div</gi> constitute the <ident type='class'>model.divPart</ident> class;
        those which appear as content of a <gi>bibl</gi> constitute the <ident
        type='class'
      >model.biblPart</ident> class. If, however, a model class has a name containing
          <val>like</val>, such as <ident type='class'>model.biblLike</ident> or <ident
        type='class'
      >model.nameLike</ident>, the implication is that its members all have some additional
        semantic property in common, for example containing a bibliographic description, or
        containing some form of name, respectively. These semantically-motivated classes often
        provide a useful way of dividing up large structurally-motivated classes: for example, the
        very general structural class <ident type='class'>model.pPart.data</ident> (<soCalled>data
          elements that form part of a paragraph</soCalled>) has four semantically-motivated member
        classes (<ident type='class'>model.addressLike</ident>, <ident type='class'>model.dateLike</ident>, <ident
        type='class'
      >model.measureLike</ident>, and <ident
        type='class'
      >model.nameLike</ident>), the last of these being itself a superclass with
        several members.</p>
      <p>Although most classes are defined by the <ident type='module'>tei</ident> infrastructure
        module, a class cannot be populated unless some other specific module is included in a
        schema, since element declarations are contained by modules. Classes are not declared
          <soCalled>top down</soCalled>, but instead gain their members as a consequence of
        individual elements' declaration of their membership. The same class may therefore contain
        different members, depending on which modules are active. Consequently, the content model of
        a given element (being expressed in terms of model classes) may differ depending on which
        modules are active. </p>
      <p>Some classes contain only a single member, even when all modules are loaded. One reason for
        declaring such a class is to make it easier for a customization to add new member elements
        in a specific place, particularly in areas where the TEI does not make fully elaborated
        proposals. For example, the TEI class <ident type='class'>model.rdgLike</ident>, initially
        empty, is expanded by the <ident type='module'>textcrit</ident> module to include just the
        TEI <gi>rdg</gi> element. A project wishing to add an alternative way of structuring
        text-critical information could do so by defining their own elements and adding it to this
        class.</p>
      <p>Another reason for declaring single-member classes is where the class members are not
        needed in all documents, but appear in the same place as elements which are very frequently
        required. For example, the specialized element <gi>g</gi> used to represent a non-Unicode
        character or glyph is provided as the only member of the <ident
        type='class'
      >model.gLike</ident> class when the <ident type='module'>gaiji</ident> module is added to
        a schema. References to this class are included in almost every content model, since if it
        is used at all the <gi>g</gi> must be available wherever text is available; however these
        references have no effect unless the gaiji module is loaded.</p>
      <p>At the other end of the scale, a few of the classes predefined by the tei module are
        subsequently populated with very many members. For example, the class <ident
        type='class'
      >model.pPart.edit</ident> groups all the classes of element for simple editorial
        correction and transcription which can appear within a <gi>p</gi> or paragraph element. The
          <ident type='module'>core</ident> module alone adds more than fifty elements to this
        class; the <ident type='module'>namesdates</ident> module adds another twenty, as does the
          <ident type='module'>tagdocs</ident> module. Since the <gi>p</gi> element is one of the
        basic building blocks of a TEI document it is not surprising that each module will need to
        add elements to it. The class system here provides a very convenient way of controlling the
        resulting complexity. Typically, elements are not added directly to these very general
        classes, but via some intermediate semantically-motivated class. </p>
      <p>Just as there are a few classes which have a single member, so there are some classes which
        are used only once in the TEI architecture. These classes, which have no superclass and
        therefore do not fit into the class hierarchy defined here, are a convenient way of
        maintaining elements which are highly structured internally, but which appear from the
        outside to be uniform objects like others at the same level.<note place='bottom'>In former
          editions of these Guidelines, such elements were known metaphorically as
            <soCalled>crystals</soCalled>.</note> Members of such classes can only ever appear
        within one element, or one class of elements. For example, the class <ident
        type='class'
      >model.addrPart</ident> is used only to express the content model for the element
          <gi>address</gi>; it references some other classes of elements, which can appear
        elsewhere, and also some elements which can only appear inside an address.</p>
      <div xml:id='STBTC'>
        <head>Informal Element Classifications </head>
        <p>Most TEI elements may also be informally classified as belonging to one of the following
          groupings: <list type='gloss'>
          <label>
            <term>divisions</term>
          </label>
          <item>high level, possibly self-nesting, major divisions of texts. These elements
              populate such classes as <ident type='class'>model.divLike</ident> or <ident
            type='class'
          >model.div1Like</ident>, and typically form the largest component units
              of a text. </item>
          <label>
            <term>chunks</term>
          </label>
          <item>elements such as paragraphs and other paragraph-level elements, which can appear
              directly within texts or within divisions of them, but not (usually) within other
              chunks. These elements populate the class <ident type='class'>model.divPart</ident>,
              either directly or by means of other classes such as <ident
            type='class'
          >model.pLike</ident> (paragraph-like elements), <ident type='class'>model.entryLike</ident>, etc.</item>
          <label>
            <term>phrase-level elements</term>
          </label>
          <item>elements such as highlighted phrases, book titles, or editorial corrections which
              can occur only within chunks, but not between them (and thus cannot appear directly
              within a division). These elements populate the class <ident type='class'>model.phrase</ident>.<note
            place='bottom'
          >Note that in this context,
                  <term>phrase</term> means any string of characters, and can apply to individual
                words, parts of words, and groups of words indifferently; it does not refer only to
                linguistically-motivated phrasal units. This may cause confusion for readers
                accustomed to applying the word in a more restrictive sense.</note></item>
        </list>
        </p>
        <p>The TEI also identifies two further groupings derived from these three: <list type='gloss'>
          <label>
            <term>inter-level elements</term>
          </label>
          <item>elements such as lists, notes, quotations, etc. which can appear either between
              chunks (as children of a <gi>div</gi>) or within them; these elements populate the
              class <ident type='class'>model.inter</ident>. Note that this class is not a superset
              of the <ident type='class'>model.phrase</ident> and <ident
            type='class'
          >model.divPart</ident> classes but rather a distinct grouping of elements which are
              both chunk-like and phrase-like. However, the classes <ident type='class'>model.phrase</ident>, <ident
            type='class'
          >model.pLike</ident>, and <ident type='class'>model.inter</ident> are all disjoint.</item>
          <label>
            <term>components</term>
          </label>
          <item>elements which can appear directly within texts or text divisions; this is a
              combination of the inter- and chunk- level elements defined above. These elements
              populate the class <ident type='class'>model.common</ident>, which is defined as a
              superset of the classes <ident type='class'>model.divPart</ident>, <ident
            type='class'
          >model.inter</ident>, and (when the dictionary module is included in a schema)
                <ident type='class'>model.entryLike</ident>.</item>
        </list> Broadly speaking, the front, body, and back of a text each comprises a series of
          components, optionally grouped into divisions. </p>
        <p>As noted above, some elements do not belong to any model class, and some model classes
          are not readily associated with any of the above informal groupings. However, over
          two-thirds of the <?insert totalElements?> elements defined in the present edition of
          these Guidelines are classified in this way, and future editions of these recommendations
          will extend and develop this classification scheme.</p>
        <p>A complete alphabetical list of all model classes is provided in <ptr target='#REF-CLASSES-MODEL' />.</p>
        <!-- all model class declarations: nb order is critical -->
        <!-- inline things -->
        <xi:include href='../../Specs/model.nameLike.agent.xml' />
        <xi:include href='../../Specs/model.segLike.xml' />
        <xi:include href='../../Specs/model.hiLike.xml' />
        <xi:include href='../../Specs/model.emphLike.xml' />
        <xi:include href='../../Specs/model.highlighted.xml' />
        <xi:include href='../../Specs/model.dateLike.xml' />
        <xi:include href='../../Specs/model.dimLike.xml' />
        <xi:include href='../../Specs/model.measureLike.xml' />
        <xi:include href='../../Specs/model.egLike.xml' />
        <xi:include href='../../Specs/model.graphicLike.xml' />
        <xi:include href='../../Specs/model.offsetLike.xml' />
        <xi:include href='../../Specs/model.pPart.msdesc.xml' />
        <xi:include href='../../Specs/model.pPart.editorial.xml' />
        <xi:include href='../../Specs/model.pPart.transcriptional.xml' />
        <xi:include href='../../Specs/model.pPart.edit.xml' />
        <xi:include href='../../Specs/model.linePart.xml' />
        <xi:include href='../../Specs/model.ptrLike.xml' />
        <xi:include href='../../Specs/model.lPart.xml' />
        <xi:include href='../../Specs/model.global.meta.xml' />
        <xi:include href='../../Specs/model.milestoneLike.xml' />
        <xi:include href='../../Specs/model.gLike.xml' />
        <xi:include href='../../Specs/model.oddDecl.xml' />
        <xi:include href='../../Specs/model.oddRef.xml' />
        <xi:include href='../../Specs/model.phrase.xml.xml' />
        <xi:include href='../../Specs/model.specDescLike.xml' />
        <!-- inter level -->
        <xi:include href='../../Specs/model.biblLike.xml' />
        <xi:include href='../../Specs/model.headLike.xml' />
        <xi:include href='../../Specs/model.labelLike.xml' />
        <xi:include href='../../Specs/model.listLike.xml' />
        <xi:include href='../../Specs/model.noteLike.xml' />
        <xi:include href='../../Specs/model.lLike.xml' />
        <xi:include href='../../Specs/model.pLike.xml' />
        <!-- used by model.divPart -->
        <xi:include href='../../Specs/model.stageLike.xml' />
        <xi:include href='../../Specs/model.featureVal.complex.xml' />
        <xi:include href='../../Specs/model.featureVal.single.xml' />
        <xi:include href='../../Specs/model.entryPart.xml' />
        <xi:include href='../../Specs/model.entryPart.top.xml' />
        <xi:include href='../../Specs/model.eventLike.xml' />
        <xi:include href='../../Specs/model.global.edit.xml' />
        <xi:include href='../../Specs/model.global.spoken.xml' />
        <xi:include href='../../Specs/model.divPart.xml' />
        <xi:include href='../../Specs/model.persStateLike.xml' />
        <xi:include href='../../Specs/model.personLike.xml' />
        <xi:include href='../../Specs/model.personPart.xml' />
        <xi:include href='../../Specs/model.placeNamePart.xml' />
        <xi:include href='../../Specs/model.placeStateLike.xml' />
        <xi:include href='../../Specs/model.orgPart.xml' />
        <xi:include href='../../Specs/model.publicationStmtPart.agency.xml' />
        <xi:include href='../../Specs/model.publicationStmtPart.detail.xml' />
        <xi:include href='../../Specs/model.availabilityPart.xml' />
        <xi:include href='../../Specs/model.certLike.xml' />
        <xi:include href='../../Specs/model.descLike.xml' />
        <xi:include href='../../Specs/model.identEquiv.xml' />
        <xi:include href='../../Specs/model.identSynonyms.xml' />
        <xi:include href='../../Specs/model.quoteLike.xml' />
        <xi:include href='../../Specs/model.attributable.xml' />
        <xi:include href='../../Specs/model.rdgLike.xml' />
        <xi:include href='../../Specs/model.respLike.xml' />
        <xi:include href='../../Specs/model.divWrapper.xml' />
        <xi:include href='../../Specs/model.divTopPart.xml' />
        <xi:include href='../../Specs/model.divTop.xml' />
        <xi:include href='../../Specs/model.frontPart.drama.xml' />
        <xi:include href='../../Specs/model.pLike.front.xml' />
        <xi:include href='../../Specs/model.divBottomPart.xml' />
        <xi:include href='../../Specs/model.divBottom.xml' />
        <xi:include href='../../Specs/model.titlepagePart.xml' />
        <xi:include href='../../Specs/model.msQuoteLike.xml' />
        <xi:include href='../../Specs/model.msItemPart.xml' />
        <xi:include href='../../Specs/model.choicePart.xml' />
        <xi:include href='../../Specs/model.recordingPart.xml' />
        <!-- in TS-->
        <xi:include href='../../Specs/model.imprintPart.xml' />
        <xi:include href='../../Specs/model.catDescPart.xml' />
        <xi:include href='../../Specs/model.settingPart.xml' />
        <xi:include href='../../Specs/model.textDescPart.xml' />
        <xi:include href='../../Specs/model.castItemPart.xml' />
        <xi:include href='../../Specs/model.physDescPart.xml' />
        <xi:include href='../../Specs/model.addressLike.xml' />
        <xi:include href='../../Specs/model.nameLike.xml' />
        <xi:include href='../../Specs/model.persNamePart.xml' />
        <!-- from ND -->
        <xi:include href='../../Specs/model.global.xml' />
        <xi:include href='../../Specs/model.featureVal.xml' />
        <xi:include href='../../Specs/model.biblPart.xml' />
        <xi:include href='../../Specs/model.frontPart.xml' />
        <!-- These classes refer only to level 1 or to primitive lowlevel classes or to elements -->
        <xi:include href='../../Specs/model.addrPart.xml' />
        <xi:include href='../../Specs/model.pPart.data.xml' />
        <xi:include href='../../Specs/model.inter.xml' />
        <xi:include href='../../Specs/model.cmc.xml' />
        <xi:include href='../../Specs/model.common.xml' />
        <!-- needs model.inter -->
        <xi:include href='../../Specs/model.phrase.xml' />
        <!-- needs model.phrase -->
        <xi:include href='../../Specs/model.paraPart.xml' />
        <xi:include href='../../Specs/model.limitedPhrase.xml' />
        <xi:include href='../../Specs/model.divLike.xml' />
        <xi:include href='../../Specs/model.divGenLike.xml' />
        <xi:include href='../../Specs/model.div1Like.xml' />
        <xi:include href='../../Specs/model.div2Like.xml' />
        <xi:include href='../../Specs/model.div3Like.xml' />
        <xi:include href='../../Specs/model.div4Like.xml' />
        <xi:include href='../../Specs/model.div5Like.xml' />
        <xi:include href='../../Specs/model.div6Like.xml' />
        <xi:include href='../../Specs/model.div7Like.xml' />
        <!-- remainder are left overs -->
        <xi:include href='../../Specs/model.annotationLike.xml' />
        <xi:include href='../../Specs/model.annotationPart.body.xml' />
        <xi:include href='../../Specs/model.applicationLike.xml' />
        <xi:include href='../../Specs/model.teiHeaderPart.xml' />
        <xi:include href='../../Specs/model.sourceDescPart.xml' />
        <xi:include href='../../Specs/model.encodingDescPart.xml' />
        <xi:include href='../../Specs/model.editorialDeclPart.xml' />
        <xi:include href='../../Specs/model.profileDescPart.xml' />
        <xi:include href='../../Specs/model.standOffPart.xml' />
      </div>
    </div>
  </div>
  <div type='div2' xml:id='STmacros'>
    <head>Macros</head>
    <p>The infrastructure module defined by this chapter also declares a number of
        <term>macros</term>, or shortcut names for frequently occurring parts of other declarations.
      Macros are used in two ways in the TEI scheme: to stand for frequently-encountered content
      models, or parts of content models (<ptr target='#STECST' />); and to stand for attribute
      datatypes (<ptr target='#DTYPES' />).<!--Macros are implemented
as patterns in the RELAX NG schema fragments, and as parameter
entities in the XML DTD fragments.--></p>
    <div type='div3' xml:id='STECST'>
      <head>Standard Content Models</head>
      <p>As far as possible, the TEI schemas use the following set of frequently-encountered content
        models to help achieve consistency among different elements. <specList>
        <specDesc key='macro.paraContent' />
        <specDesc key='macro.limitedContent' />
        <specDesc key='macro.phraseSeq' />
        <specDesc key='macro.phraseSeq.limited' />
        <specDesc key='macro.specialPara' />
        <specDesc key='macro.xtext' />
      </specList>
      </p>
      <!-- MDH 2013-04-25: Processing instructions to insert content per 
      https://sourceforge.net/p/tei/bugs/512/. -->
      <!--    NOTE: These "insert" processing instructions are processed in P5/Utilities/expand.xsl.  -->
      <p>The present version of the TEI Guidelines includes some <?insert totalElements?> different
        elements. <ptr target='#tab-content-models' /> shows, in descending order of frequency, the
        seven most commonly used content models.<?insert tab-content-models?></p>
      <specGrp>
        <xi:include href='../../Specs/macro.abContent.xml' />
        <xi:include href='../../Specs/macro.paraContent.xml' />
        <xi:include href='../../Specs/macro.limitedContent.xml' />
        <xi:include href='../../Specs/macro.phraseSeq.xml' />
        <xi:include href='../../Specs/macro.phraseSeq.limited.xml' />
        <xi:include href='../../Specs/macro.specialPara.xml' />
        <xi:include href='../../Specs/macro.xtext.xml' />
      </specGrp>
    </div>
    <div type='div3' xml:id='DTYPES'>
      <head>Datatype Specifications</head>
      <p>The values which attributes may take in a TEI schema are defined, for the most part, by
        reference to a TEI <term>datatype specification</term>. Each such specification is defined
        in terms of other primitive datatypes, derived mostly from <ref target='#XSD2'>W3C Schema
          Datatypes</ref>, literal values, or other datatypes. This indirection makes it possible
        for a TEI application to set constraints either globally or in individual cases, by
        redefining the datatype definition or the reference to it respectively. In some cases, the
        TEI datatype includes additional usage constraints which cannot be enforced by existing
        schema languages, although a TEI-compliant processor should attempt to validate them (see
        further discussion in chapter <ptr target='#CF' />).</p>
      <p>The following element is used to define a TEI datatype: <specList>
        <specDesc key='dataSpec' />
      </specList>
      </p>
      <p>TEI-defined datatypes may be grouped into those which define normalized values for numeric
        quantities, probabilities, or temporal expressions, those which define various kinds of
        shorthand codes or keys, and those which define pointers or links.</p>
      <p>The following datatypes are used for attributes which are intended to hold normalized
        values of various kinds. First, expressions of quantity or probability: <specList>
        <specDesc key='teidata.certainty' />
        <specDesc key='teidata.probability' />
        <specDesc key='teidata.numeric' />
        <specDesc key='teidata.interval' />
        <specDesc key='teidata.count' />
      </specList>
      </p>
      <p>Examples of attributes using the <ident type='datatype'>teidata.probability</ident>
        datatype include <att>degree</att> on <gi>damage</gi> or <gi>certainty</gi>; examples of
          <ident type='datatype'>teidata.numeric</ident> include <att>quantity</att> on members of
        the <ident type='class'>att.measurement</ident> class or <att>value</att> on
          <gi>numeric</gi>; examples of <ident type='datatype'>teidata.count</ident> include
          <att>cols</att> on <gi>cell</gi> and <gi>table</gi>.</p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-1' n='Numeric Datatypes'>
        <xi:include href='../../Specs/teidata.certainty.xml' />
        <xi:include href='../../Specs/teidata.probability.xml' />
        <xi:include href='../../Specs/teidata.numeric.xml' />
        <xi:include href='../../Specs/teidata.interval.xml' />
        <xi:include href='../../Specs/teidata.count.xml' />
      </specGrp>
      <p>Next, the datatypes used for attributes which are intended to hold normalized dates or
        times, durations, truth values, and language identifiers: <specList>
        <specDesc key='teidata.duration.w3c' />
        <!-- see ND <specDesc key="teidata.duration.iso"/> -->
        <specDesc key='teidata.temporal.w3c' />
        <!-- temporary working placement -->
        <specDesc key='teidata.temporal.working' />
        <!-- see ND <specDesc key="teidata.temporal.iso"/> -->
        <specDesc key='teidata.truthValue' />
        <specDesc key='teidata.xTruthValue' />
        <specDesc key='teidata.language' />
      </specList>
      </p>
      <p>Note that in each of these cases the values used are those
      recommended by existing international standards: ISO 8601 as
      profiled by <ref target='#XSD2'>XML Schema Part 2: Datatypes
      Second Edition</ref> in the case of durations, times, and
      date; W3C Schema datatypes in the case of truth values; and BCP
      47 in the case of language<!--; and ISO 5218 in the case of
      sex-->.</p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-2' n='Normalized Datatypes'>
        <xi:include href='../../Specs/teidata.temporal.w3c.xml' />
        <xi:include href='../../Specs/teidata.temporal.working.xml' />
        <!-- included in ND <xi:include href="../../Specs/teidata.duration.iso.xml"/> -->
        <!-- included in ND <xi:include href="../../Specs/teidata.temporal.iso.xml"/> -->
        <xi:include href='../../Specs/teidata.duration.w3c.xml' />
        <xi:include href='../../Specs/teidata.truthValue.xml' />
        <xi:include href='../../Specs/teidata.xTruthValue.xml' />
        <xi:include href='../../Specs/teidata.language.xml' />
      </specGrp>
      <p>The following datatypes have more specialized uses: <specList>
        <specDesc key='teidata.namespace' />
        <specDesc key='teidata.namespaceOrName' />
        <specDesc key='teidata.outputMeasurement' />
        <specDesc key='teidata.pattern' />
        <specDesc key='teidata.point' />
        <specDesc key='teidata.pointer' />
        <specDesc key='teidata.authority' />
        <specDesc key='teidata.version' />
        <specDesc key='teidata.versionNumber' />
        <specDesc key='teidata.replacement' />
        <specDesc key='teidata.xpath' />
      </specList>
      </p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-3' n='Notation and pointer datatypes'>
        <xi:include href='../../Specs/teidata.namespace.xml' />
        <xi:include href='../../Specs/teidata.namespaceOrName.xml' />
        <xi:include href='../../Specs/teidata.outputMeasurement.xml' />
        <xi:include href='../../Specs/teidata.pattern.xml' />
        <xi:include href='../../Specs/teidata.point.xml' />
        <xi:include href='../../Specs/teidata.pointer.xml' />
        <xi:include href='../../Specs/teidata.authority.xml' />
        <xi:include href='../../Specs/teidata.version.xml' />
        <xi:include href='../../Specs/teidata.versionNumber.xml' />
        <xi:include href='../../Specs/teidata.replacement.xml' />
        <xi:include href='../../Specs/teidata.xpath.xml' />
      </specGrp>
      <p>By far the largest number of TEI attributes take values which are coded values or names of
        some kind. These values may be constrained or defined in a number of different ways, each of
        which is given a different name, as follows: <specList>
        <specDesc key='teidata.word' />
        <specDesc key='teidata.text' />
        <specDesc key='teidata.name' />
        <specDesc key='teidata.enumerated' />
        <specDesc key='teidata.gender' />
        <specDesc key='teidata.sex' />
        <specDesc key='teidata.xmlName' />
        <specDesc key='teidata.prefix' />
      </specList>
      </p>
      <p>Attributes of type <ident type='datatype'>teidata.word</ident>, such as <att>age</att> on
          <gi>person</gi>, are used to supply an identifier expressed as any kind of single token or
        word. The TEI places a few constraints on the characters which may be used for this purpose:
        only Unicode characters classified as letters, digits, punctuation characters, or symbols
        can appear in an attribute value of this kind. Note in particular that such values cannot
        include whitespace characters. Legal values include <val>cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e_content</val>, or <val>xml:id</val>, but not <val>grand
          wazoo</val>. Attributes of this kind are sometimes used to associate (by co-reference)
        elements of different types.</p>
      <p>Where identifiers are defined externally, for example as part of a database or file system,
        the inability to include whitespace or other special characters in a value may be
        problematic. In other cases, it may also be simply more convenient to supply a short
        sequence of natural language words including spaces as a single value. For these reasons, we
        also provide a datatype <ident>teidata.text</ident> which does permit whitespace and indeed
        any other Unicode character. Legal values include <val>cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e-content</val>, <val>xml:id</val>, and <val>grand wazoo</val>. This
        datatype should be used with care since XML will not normalize whitespace characters within
        it: for example the values <code>n="a  b"</code> (two spaces) and <code>n="a   b"</code> (three
        spaces) would be considered distinct. This case should be distinguished from that of an
        attribute permitting multiple values, each of which may be separated by whitespace which
          <emph>will</emph> be normalized (see further <ptr target='#TD-datatypes' />). </p>
      <p>Attributes of type <ident type='datatype'>teidata.name</ident> are similar to those of type
          <ident type='datatype'>teidata.word</ident>, but with the additional constraint that they
        must be legal XML identifiers, as defined by the XML 1.0 specification, or successors.
        Hence, they may not begin with digits or punctuation characters. Legal identifiers include
          <val>cholmondeley</val>, <val>été</val>, <val>e_content</val>, or <val>xml:id</val>, but
        not <val>grand wazoo</val> or <val>1234</val>. Attributes of this kind are typically used to
      represent XML element or attribute names.</p>
      <p>Attributes of type <ident type='datatype'>teidata.xmlName</ident> are similar to those of
      type <ident type='datatype'>teidata.name</ident>, but with the
      additional constraint that they must not contain a colon
      character (<mentioned>:</mentioned>, U+003A). Thus attributes of
      this kind are used to represent XML element or attribute names
      that do not have a namespace prefix.</p>
      <p>Attributes of type <ident type='datatype'>teidata.prefix</ident>, such as <att>ident</att>
      of <gi>prefixDef</gi>, are restricted to strings that form legal
      URI prefixes.<note place='bottom'>Technically <ref target='https://tools.ietf.org/html/rfc3986#section-3.1'>the
      specification</ref> permits the 26 uppercase letters
      <mentioned>A-Z</mentioned>; however, since <quote>the canonical
      form is lowercase and documents that specify schemes must do so
      with lowercase letters</quote>, the TEI <ident type='datatype'>teidata.prefix</ident> datatype does not permit
      uppercase letters.</note> Examples of valid values are
      <val>http</val>, <val>https</val>, <val>tn3270</val>,
      <val>xmlrpc.beep</val>, and <val>view-source</val>.</p>
      <p>Attributes of type <ident type='datatype'>teidata.enumerated</ident>, such as
          <att>new</att> on <gi>shift</gi> or <att>evidence</att> supplied by <ident
        type='class'
      >att.editLike</ident>, have the same definition as <ident
        type='datatype'
      >teidata.word</ident> above, with the added constraint that the word supplied is taken
        from a specific list of possibilities. In each case, the element or class specification
        which includes the definition for the attribute will also contain a list of possible values,
        together with a prose description of their intended significance. This list may be open (in
        which case the list is advisory), or closed (in which case it determines the range of legal
        values). In this latter case, the datatype will not be <ident
        type='datatype'
      >teidata.enumerated</ident>, but an explicit list of the possible values.</p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-4' n='Coded value datatypes'>
        <xi:include href='../../Specs/teidata.word.xml' />
        <xi:include href='../../Specs/teidata.text.xml' />
        <xi:include href='../../Specs/teidata.name.xml' />
        <xi:include href='../../Specs/teidata.xmlName.xml' />
        <xi:include href='../../Specs/teidata.prefix.xml' />
        <xi:include href='../../Specs/teidata.enumerated.xml' />
        <xi:include href='../../Specs/teidata.gender.xml' />
        <xi:include href='../../Specs/teidata.sex.xml' />
      </specGrp>
      <p>An attribute may, of course, take more than one value of a given type, for example a list
        of pointer values, or a list of words. In the TEI scheme, this information is regarded as a
        property of the <gi>datatype</gi> element used to document the attribute in question rather
        than as a distinct <soCalled>datatype</soCalled>, and is provided by the
          <att>minOccurs</att> or <att>maxOccurs</att> attribute. See further <ptr target='#TD-datatypes' />.</p>
      <p>In a small number of cases, an attribute may take a value of either one datatype or
        another. These cases are considered as distinct datatypes: <specList>
        <specDesc key='teidata.probCert' />
        <specDesc key='teidata.unboundedCount' />
        <specDesc key='teidata.nullOrName' />
      </specList>
      </p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-5' n='Complex datatypes'>
        <xi:include href='../../Specs/teidata.probCert.xml' />
        <xi:include href='../../Specs/teidata.unboundedCount.xml' />
        <xi:include href='../../Specs/teidata.nullOrName.xml' />
      </specGrp>
    </div>
  </div>
  <div type='div2' xml:id='STOV'>
    <head>The TEI Infrastructure Module</head>
    <p>The <ident type='module'>tei</ident> module defined by this chapter is a required component
      of any TEI schema. It provides declarations for all datatypes, and initial declarations for
      the attribute classes, model classes, and macros used by other modules in the TEI scheme. Its
      components are listed below in alphabetical order:
      <moduleSpec xml:id='DSTTEI2' ident='tei' type='core'>
      <idno type='FPI'>TEI Infrastructure</idno>
      <desc
        xml:lang='en'
        versionDate='2018-07-12'
      >Declarations for classes, datatypes, and macros available to all TEI modules</desc>
      <desc xml:lang='fr' versionDate='2018-07-09'>Infrastructure de la TEI</desc>
      <desc xml:lang='zh-TW' versionDate='2018-07-09'>所有TEI模組可用的元素集、資料類型、巨集指令之宣告</desc>
      <desc
        xml:lang='it'
        versionDate='2018-07-09'
      >Dichiarazione di classi, tipi di dati (datatype)e macro disponibili in tutti i moduli TEI</desc>
      <desc
        xml:lang='pt'
        versionDate='2018-07-09'
      >Declaraçoes de classes, tipos de dados, e macros disponíveis em todos os módulos TEI </desc>
      <desc xml:lang='ja' versionDate='2018-07-09'>全TEIモジュールで使用可能なデータ型，クラス，マクロ。</desc>
    </moduleSpec>
    </p>
    <p>The order in which declarations are made within the infrastructure module is critical, since
      several class declarations refer to others, which must therefore precede them. Other
      constraints on the order of declarations derive from the way in which the modularity of the
      TEI scheme is implemented in different schema languages. The XML DTD fragment implementing
      this TEI module makes extensive use of <term>parameter entities</term> and <term>marked
        sections</term> to effect a kind of conditional construction; the RELAX NG schema fragment
      similarly predeclares a number of patterns with null (<soCalled>notAllowed</soCalled>) values.
      These issues are further discussed in chapter <ptr target='#IM' />.</p>
  </div>
</div>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div xmlns='http://www.tei-c.org/ns/1.0' xmlns:xi='http://www.w3.org/2001/XInclude' type='div1' xml:id='ST' n='3'>
  <head>The TEI Infrastructure</head>
  <p>This chapter describes the infrastructure for the encoding scheme defined by these Guidelines.
    It introduces the conceptual framework within which the following chapters are to be understood,
    and the means by which that conceptual framework is implemented. It assumes some familiarity
    with XML and XML schemas (see chapter <ptr target='#SG' />) but is intended to be accessible to
    any user of these Guidelines. Other chapters supply further technical details, in particular
    chapter <ptr target='#TD' /> which describes the XML schema used to express these Guidelines
    themselves, and chapter <ptr target='#USE' /> which combines a discussion of modification and
    conformance issues with a description of the intended behaviour of an ODD processor; these
    chapters should be read by anyone intending to implement a new TEI-based system.</p>
  <p>The TEI encoding scheme consists of a number of <term>modules</term>, each of which declares
    particular XML elements and their attributes. Part of an element's declaration includes its
    assignment to one or more element <term>classes</term>. Another part defines its possible
    content and attributes with reference to these classes. This indirection gives the TEI system
    much of its strength and its flexibility. Elements may be combined more or less freely to form a
      <term>schema</term> appropriate to a particular set of requirements. It is also easy to add
    new elements which reference existing classes or elements to a schema, as it is to exclude some
    of the elements provided by any module included in a schema.</p>
  <p>In principle, a TEI schema may be constructed using any combination of modules. However,
    certain TEI modules are of particular importance, and should always be included in all but
    exceptional circumstances: the module <ident type='module'>tei</ident> described in the present
    chapter is of this kind because it defines classes, macros, and datatypes which are used by all
    other modules. The <ident type='module'>core</ident> module, defined in chapter <ptr
    target='#CO'
  /> contains declarations for elements and attributes which are likely to be needed
    in almost any kind of document, and is therefore recommended for global use. The <ident
    type='module'
  >header</ident> module defined in chapter <ptr target='#HD' /> provides
    declarations for the metadata elements and attributes constituting the TEI header, a component
    which is required for TEI conformance, while the <ident type='module'>textstructure</ident>
    module defined in chapter <ptr target='#DS' /> declares basic structural elements needed for the
    encoding of most book-like objects. Most schemas will therefore need to include these four
    modules.<!--, but are free to mix and match them
with others.--></p>
  <p>The specification for a TEI schema is itself a TEI document, using elements from the module
    described in chapter <ptr target='#TD' />: we refer to such a document informally as an
      <term>ODD</term> document, from the design goal originally formulated for the system: <q>One
      Document Does it all</q>. Stylesheets for maintaining and processing ODD documents are
    maintained by the TEI, and these Guidelines are also maintained as such a document. As further
    discussed in <ptr target='#IM' />, an ODD document can be processed to generate a schema
    expressed using any of the three schema languages currently in wide use: the XML DTD language,
    the ISO RELAX NG language, or the W3C Schema language, as well as to generate documentation such
    as the <title>Guidelines</title> and their associated web site.</p>
  <p>The bulk of this chapter describes the TEI infrastructure module itself. Although it may be
    skipped at a first reading, an understanding of the topics addressed here is essential for
    anyone planning to take full advantage of the TEI customization techniques described in chapter
      <ptr target='#MD' />.</p>
  <p>The chapter begins by briefly characterizing each of the modules available in the TEI scheme.
    Section <ptr target='#STIN' /> describes in general terms the method of constructing a TEI schema
    in a specific schema language such as XML DTD language, RELAX NG, or W3C Schema.</p>
  <p>The next and largest part of the chapter introduces the attribute and element classes used to
    define groups of elements and their characteristics (section <ptr target='#STEC' />).</p>
  <p>Finally, section <ptr target='#STmacros' /> introduces the concept of <term>macros</term>, which
    are used to express some commonly used content models, and lists the <term>datatypes</term> used
    to constrain the range of legal values for TEI attributes (section <ptr target='#DTYPES' />). </p>
  <div type='div2' xml:id='STMA'>
    <head>TEI Modules</head>
    <p>These Guidelines define several hundred elements and attributes for marking up documents of
      any kind. Each definition has the following components: <list rend='simple'>
      <item>a prose description</item>
      <item>a formal declaration, expressed using a special-purpose XML vocabulary defined by
          these Guidelines in combination with elements taken from the ISO schema language RELAX
          NG</item>
      <item>usage examples</item>
    </list></p>
    <p>Each chapter of these Guidelines presents a group of related elements, and also defines a
      corresponding set of declarations, which we call a <term>module</term>. All the definitions
      are collected together in the reference sections provided as an appendix. Formal declarations
      for a given chapter are collected together within the corresponding module. For convenience,
      each element is assigned to a single module, typically for use in some specific application
      area, or to support a particular kind of usage. A module is thus simply a convenient way of
      grouping together a number of associated element declarations. In the simple case, a TEI
      schema is made by combining together a small number of modules, as further described in
      section <ptr target='#STIN' /> below.</p>
    <p>The following table lists the modules defined by the current release of these Guidelines: 
      <table xml:id='tab-mods'>
      <!-- following table generated by P5/Utilities/generate_module_table.xsl at 2024-11-16T16:54:39-05:00 -->
      <!-- based on P5 Version 4.9.0a. Last updated on 9th November 2024, revision 28371d145 -->
      <row role='label'>
        <cell>Module name</cell>
        <cell>Where defined</cell>
        <cell>Formal public identifier</cell>
      </row>
      <row>
        <cell>tei</cell>
        <cell>
          <ptr target='#ST' />
        </cell>
        <cell>TEI Infrastructure</cell>
      </row>
      <row>
        <cell>header</cell>
        <cell>
          <ptr target='#HD' />
        </cell>
        <cell>Common Metadata</cell>
      </row>
      <row>
        <cell>core</cell>
        <cell>
          <ptr target='#CO' />
        </cell>
        <cell>Common Core</cell>
      </row>
      <row>
        <cell>textstructure</cell>
        <cell>
          <ptr target='#DS' />
        </cell>
        <cell>Default Text Structure</cell>
      </row>
      <row>
        <cell>gaiji</cell>
        <cell>
          <ptr target='#WD' />
        </cell>
        <cell>Character and Glyph Documentation</cell>
      </row>
      <row>
        <cell>verse</cell>
        <cell>
          <ptr target='#VE' />
        </cell>
        <cell>Verse</cell>
      </row>
      <row>
        <cell>drama</cell>
        <cell>
          <ptr target='#DR' />
        </cell>
        <cell>Performance Texts</cell>
      </row>
      <row>
        <cell>spoken</cell>
        <cell>
          <ptr target='#TS' />
        </cell>
        <cell>Transcribed Speech</cell>
      </row>
      <row>
        <cell>cmc</cell>
        <cell>
          <ptr target='#CMC' />
        </cell>
        <cell>TEI-CMC</cell>
      </row>
      <row>
        <cell>dictionaries</cell>
        <cell>
          <ptr target='#DI' />
        </cell>
        <cell>Dictionaries</cell>
      </row>
      <row>
        <cell>msdescription</cell>
        <cell>
          <ptr target='#MS' />
        </cell>
        <cell>Manuscript Description</cell>
      </row>
      <row>
        <cell>transcr</cell>
        <cell>
          <ptr target='#PH' />
        </cell>
        <cell>Transcription of Primary Sources</cell>
      </row>
      <row>
        <cell>textcrit</cell>
        <cell>
          <ptr target='#TC' />
        </cell>
        <cell>Text Criticism</cell>
      </row>
      <row>
        <cell>namesdates</cell>
        <cell>
          <ptr target='#ND' />
        </cell>
        <cell>Names, dates, persons and places</cell>
      </row>
      <row>
        <cell>figures</cell>
        <cell>
          <ptr target='#FT' />
        </cell>
        <cell>Tables, Formulæ, Notated Music, Figures</cell>
      </row>
      <row>
        <cell>corpus</cell>
        <cell>
          <ptr target='#CC' />
        </cell>
        <cell>Metadata for Language Corpora</cell>
      </row>
      <row>
        <cell>linking</cell>
        <cell>
          <ptr target='#SA' />
        </cell>
        <cell>Linking, Segmentation, and Alignment</cell>
      </row>
      <row>
        <cell>analysis</cell>
        <cell>
          <ptr target='#AI' />
        </cell>
        <cell>Analysis and Interpretation</cell>
      </row>
      <row>
        <cell>iso-fs</cell>
        <cell>
          <ptr target='#FS' />
        </cell>
        <cell>Feature Structures</cell>
      </row>
      <row>
        <cell>nets</cell>
        <cell>
          <ptr target='#GD' />
        </cell>
        <cell>Graphs, networks, and trees</cell>
      </row>
      <row>
        <cell>certainty</cell>
        <cell>
          <ptr target='#CE' />
        </cell>
        <cell>Certainty and Uncertainty</cell>
      </row>
      <row>
        <cell>tagdocs</cell>
        <cell>
          <ptr target='#TD' />
        </cell>
        <cell>Documentation Elements</cell>
      </row>
    </table>
    </p>
    <p>For each module listed above, the corresponding chapter gives a full description of the
      classes, elements, and macros which it makes available when it is included in a schema. Other
      chapters of these Guidelines explore other aspects of using the TEI scheme.</p>
  </div>
  <div type='div2' xml:id='STIN'>
    <head>Defining a TEI Schema</head>
    <p>To determine that an XML document is valid (as opposed to merely well-formed), its structure
      must be checked against a schema, as discussed in chapter <ptr target='#SG' />. For a valid TEI
      document, this schema must be a conformant TEI schema, as further defined in chapter <ptr
      target='#CF'
    />. Local systems may allow their schema to be implicit, but for interchange
      purposes the schema associated with a document <emph>must</emph> be made explicit. The method
      of doing this recommended by these Guidelines is to provide explicitly or by reference a TEI
      schema specification against which the document may be validated.</p>
    <p>A TEI-conformant schema is a specific combination of TEI modules, possibly also including
      additional declarations that modify the element and attribute declarations contained by each
      module, for example to suppress or rename some elements. The TEI provides an
      application-independent way of specifying a TEI schema by means of the <gi>schemaSpec</gi>
      element defined in chapter <ptr target='#TD' />. The same system may also be used to specify a
      schema which extends the TEI by adding new elements explicitly, or by reference to other XML
      vocabularies. In either case, the specification may be processed to generate a formal schema,
      expressed in a variety of specific schema languages, such as XML DTD language, RELAX NG, or
      W3C Schema. These output schemas can then be used by an XML processor such as a validator or
      editor to validate or otherwise process documents. Further information about the processing of
      a TEI formal specification is given in chapter <ptr target='#USE' />.</p>
    <div type='div3' xml:id='STINsimpleExample'>
      <head>A Simple Customization</head>
      <p>The simplest customization of the TEI scheme combines just the four recommended modules
        mentioned above. In ODD format, this schema specification takes this form: <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='STINsimpleExample-egXML-tv'
        xml:lang='und'
        source='#UND'
      >
        <schemaSpec ident='TEI-minimal' start='TEI'>
          <moduleRef key='tei' />
          <moduleRef key='header' />
          <moduleRef key='core' />
          <moduleRef key='textstructure' />
        </schemaSpec>
      </egXML></p>
      <p>This schema specification contains references to each of four modules, identified by the
          <att>key</att> attribute on the <gi>moduleRef</gi> element. The schema specification
        itself is also given an identifier (<ident>TEI-minimal</ident>). An ODD processor will
        generate an appropriate schema from this set of declarations, expressed using the XML DTD
        language, the ISO RELAX NG language, the W3C Schema language, or in principle any other
        adequately powerful schema language. The resulting schema may then be associated with the
        document instance by one of a number of different mechanisms, as further described in
        chapter <ptr target='#SG' />. The start point (or root element) of document instances to be
        validated against the schema is specified by means of the <att>start</att> attribute.
        Further information about the processing of an ODD specification is given in <ptr target='#IM' />. </p>
    </div>
    <div type='div3' xml:id='STINlargerExample'>
      <head>A Larger Customization</head>
      <p>These Guidelines introduce each of the modules making up the TEI scheme one by one, and
        therefore, for clarity of exposition, each chapter focusses on elements drawn from a single
        module. In reality, of course, the markup of a text will draw on elements taken from many
        different modules, partly because texts are heterogeneous objects, and partly because
        encoders have different goals. Some examples of this heterogeneity include: <list rend='bulleted'>
        <item>a text may be a collection of other texts of different types: for example, an
            anthology of prose, verse, and drama;</item>
        <item>a text may contain other smaller, embedded texts: for example, a poem or song
            included in a prose narrative;</item>
        <item>some sections of a text may be written in one form, and others in a different form:
            for example, a novel where some chapters are in prose, others take the form of
            dictionary entries, and still others the form of scenes in a play; </item>
        <item>an encoded text may include detailed analytic annotation, for example of rhetorical
            or linguistic features; </item>
        <item>an encoded text may combine a literal transcription with a diplomatic edition of the
            same or different sources; </item>
        <item>the description of a text may require additional specialized metadata elements, for
            example when describing manuscript material in detail.</item>
      </list></p>
      <p>The TEI provides mechanisms to support all of these and many other use cases. The
        architecture permits elements and attributes from any combination of modules to co-exist
        within a single schema. Within particular modules, elements and attributes are provided to
        support differing views of the <soCalled>granularity</soCalled> of a text, for example:
          <list rend='bulleted'>
        <item>a definition of a corpus or collection as a series of <gi>TEI</gi> documents,
            sharing a common TEI header (see chapter <ptr target='#CC' />)</item>
        <item>a definition of composite texts which combine optional front- and back-matter with a
            group of collected texts, themselves possibly composite (see section <ptr target='#DSGRP' />)</item>
        <item>an element for the representation of <term>embedded texts</term>, where one
            narrative appears to <soCalled>float</soCalled> within another (see section <ptr target='#DSFLT' />)</item>
      </list></p>
      <p>Subsequent chapters of these Guidelines describe in detail markup constructs appropriate
        for these and many other possible features of interest. The markup constructs can be
        combined as needed for any given set of applications or project.</p>
      <p>For example, a project aiming to produce an ambitious digital edition of a collection of
        manuscript materials, to include detailed metadata about each source, digital images of the
        content, along with a detailed transcription of each source, and a supporting biographical
        and geographical database might need a schema combining several modules, as follows: <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='STINlargerExample-egXML-kg'
        source='#UND'
      >
        <schemaSpec ident='TEI-PROJECT' start='TEI'>
          <moduleRef key='tei' />
          <moduleRef key='header' />
          <moduleRef key='core' />
          <moduleRef key='textstructure' />
          <moduleRef key='msdescription' />
          <!-- manuscript description -->
          <moduleRef key='transcr' />
          <!-- transcription of primary sources -->
          <moduleRef key='figures' />
          <!-- figures and tables -->
          <moduleRef key='namesdates' />
          <!-- names, dates, people, and places -->
        </schemaSpec>
      </egXML></p>
      <p>Alternatively, a simpler schema might be used for a part of such a project: those preparing
        the transcriptions, for example, might need only elements from the <ident type='module'>core</ident>, <ident
        type='module'
      >textstructure</ident>, and <ident
        type='module'
      >transcr</ident> modules, and might therefore prefer to use a simpler schema such as that
        generated by the following: <egXML
        xmlns='http://www.tei-c.org/ns/Examples'
        xml:id='STINlargerExample-egXML-pz'
        xml:lang='und'
        source='#UND'
      >
        <schemaSpec ident='TEI-TRANSCR' start='TEI'>
          <moduleRef key='tei' />
          <moduleRef key='core' />
          <moduleRef key='textstructure' />
          <moduleRef key='transcr' />
        </schemaSpec>
      </egXML>
      </p>
      <p>The TEI architecture also supports more detailed customization beyond the simple selection
        of modules. A schema may suppress elements from a module, suppress some of their attributes,
        change their names, or even add new elements and attributes. Detailed discussion of the kind
        of modification possible in this way is provided in <ptr target='#MD' /> and conformance
        rules relating to their application are discussed in <ptr target='#CF' />. These facilities
        are available for any schema language (though some features may not be available in all
        languages). The ODD language also makes it possible to combine TEI and non-TEI modules into
        a single schema, provided that the non-TEI module is expressed using the RELAX NG schema
        language (see further <ptr target='#ST-aliens' />).</p>
    </div>
  </div>
  <div type='div2' xml:id='STEC'>
    <head>The TEI Class System</head>
    <p>The TEI scheme distinguishes about five hundred different elements. To aid comprehension,
      modularity, and modification, the majority of these elements are formally classified in some
      way. Classes are used to express two distinct kinds of commonality among elements. The
      elements of a class may share some set of attributes, or they may appear in the same locations
      in a content model. A class is known as an <term>attribute class</term> if its members share
      attributes, and as a <term>model class</term> if its members appear in the same locations. In
      either case, an element is said to <term>inherit</term> properties from any classes of which
      it is a member. </p>
    <p>Classes (and therefore elements which are members of those classes) may also inherit
      properties from other classes. For example, supposing that class A is a member (or a
        <term>subclass</term>) of class B, any element which is a member of class A will inherit not
      only the properties defined by class A, but also those defined by class B. In such a
      situation, we also say that class B is a <term>superclass</term> of class A. The properties of
      a superclass are inherited by all members of its subclasses. </p>
    <p>A basic understanding of the classes into which the TEI scheme is organized is strongly
      recommended and is essential for any successful customization of the system.</p>
    <div type='div2' xml:id='STECAT'>
      <head>Attribute Classes</head>
      <p>An attribute class groups together elements which share some set of common attributes.
        Attribute classes are given names composed of the prefix <code>att.</code>, often followed
        by an adjective. For example, the members of the class <ident
        type='class'
      >att.canonical</ident> have in common a <att>key</att> and a <att>ref</att> attribute,
        both of which are inherited from their membership in the class rather than individually
        defined for each element. These attributes are said to be defined by (or inherited from) the
          <ident type='class'>att.canonical</ident> class. If another element were to be added to
        the TEI scheme for which these attributes were considered useful, the simplest way to
        provide them would be to make the new element a member of the <ident
        type='class'
      >att.canonical</ident> class. Note also that this method ensures that the attributes in
        question are always defined in the same way, taking the same default values etc., no matter
        which element they are attached to.</p>
      <p>Some attribute classes are defined within the <ident type='module'>tei</ident>
        infrastructural module and are thus globally available. Other attribute classes are specific
        to particular modules and thus defined in other chapters. Attributes defined by such classes
        will not be available unless the module concerned is included in a schema.</p>
      <p>The attributes provided by an attribute class are those specified by the class itself,
        either directly, or by inheritance from another class. For example, the attribute class
          <ident type='class'>att.pointing.group</ident> provides attributes <att>domains</att> and
          <att>targFunc</att> to all of its members. This class is however a subclass of the <ident
        type='class'
      >att.pointing</ident> class, from which its members also inherit the
        attributes <att>target</att>, <att>targetLang</att> and <att>evaluate</att>. Members of the
        class <ident type='class'>att.pointing</ident> will thus have these three attributes, while
        members of the class <ident type='class'>att.pointing.group</ident> will have all five.</p>
      <p>Note that some modules define superclasses of an existing infrastructural class. For
        example, the global attribute class <ident type='class'>att.divLike</ident> makes attributes
          <att>org</att> and <att>sample</att> available, while the <ident
        type='class'
      >att.metrical</ident> class, which is specific to the <ident type='module'>verse</ident>
        module, provides attributes <att>met</att>, <att>real</att>, and <att>rhyme</att>. Because
          <ident type='class'>att.metrical</ident> is defined as a superclass of <ident
        type='class'
      >att.divLike</ident>, all five of these attributes are available to elements; the
        declaration for <ident type='class'>att.metrical</ident> adds its three attributes to the
        three already defined by <ident type='class'>att.divLike</ident> when the <ident
        type='module'
      >verse</ident> module is included in a schema. If, however, this module is
        not included in a schema, then the <ident type='class'>att.divLike</ident> class supplies
        only the two attributes first mentioned.</p>
      <p>Attributes specific to particular modules are documented along with the relevant module
        rather than in the present chapter. One particular attribute class, known as <ident
        type='class'
      >att.global</ident>, is common to all modules, and is therefore described in
        some detail in the next section. A full list of all attribute classes is given in <ptr
        target='#REF-CLASSES-ATTS'
      /> below. </p>
      <div type='div2' xml:id='STGA'>
        <head>Global Attributes</head>
        <p>The following attributes are defined in the infrastructure module for every TEI element. <specList>
          <specDesc
            key='att.global'
            atts='xml:id n xml:lang rend style               rendition xml:base xml:space               source cert resp                '
          />
        </specList>
        </p>
        <p>Some of these attributes (specifically <att>xml:id</att>, <att>n</att>, <att>xml:lang</att>, 
          <att>xml:base</att> and <att>xml:space</att>) are provided by the <ident
          type='class'
        >att.global</ident> attribute class itself.
          The others are provided by one its subclasses <ident type='class'>att.global.rendition</ident>,
          <ident type='class'>att.global.responsibility</ident>, or <ident type='class'>att.global.source</ident>.
          Their usage is discussed in the following subsections.</p>
        <p>Several other globally-available
            attributes are defined by other subclasses of the <ident type='class'>att.global</ident> class. These 
          are provided by other modules, and are therefore discussed in the chapter discussing that module. 
          A brief summary table is provided in section <ptr target='#STGAothers' /> below.</p>
        <div xml:id='STGAid'>
          <head>Element Identifiers and Labels</head>
          <p>The value supplied for the <att>xml:id</att> attribute must be a legal
              <term>name</term>, as defined in the World Wide Web Consortium's <ref
            target='https://www.w3.org/TR/REC-xml/'
          >XML Recommendation</ref>. This means that it
            must begin with a letter, or the underscore character (<q>_</q>), and contain no
            characters other than letters, digits, hyphens, underscores, full stops, and certain
            combining and extension characters.<note place='bottom'>The colon is also by default a
              valid name character; however, it has a specific purpose in XML (to indicate namespace
              prefixes), and may not therefore be used in any other way within a name.</note></p>
          <p>In XML names (and thus the values of <att>xml:id</att> in an XML TEI document)
            uppercase and lowercase letters are distinguished, and thus
              <mentioned>partTime</mentioned> and <mentioned>parttime</mentioned> are two distinctly
            different names, and could (though perhaps unwisely) be used to denote two different
            element occurrences.</p>
          <p>If two elements are given the same identifier, a validating XML parser will signal a
            syntax error. The following example, therefore, is <emph>not</emph> valid: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAid-egXML-pb'
            source='#STGA-eg-4'
            valid='false'
          >
&lt;p xml:id="PAGE1"&gt;&lt;q&gt;What's it going to be then, eh?&lt;/q&gt;&lt;/p&gt; 
&lt;p xml:id="PAGE1"&gt;There was me, that is Alex, and my three droogs, that is Pete,
Georgie, and Dim, ... &lt;/p&gt;</egXML>
          </p>
          <p>For a discussion of methods of providing unique identifiers for elements, see section
              <ptr target='#CORS2' />.</p>
          <p>The <att>n</att> attribute also provides an identifying name or number for an element,
            but in this case the information need not be a legal <att>xml:id</att> value. Its value
            may be any string of characters; typically it is a number or other similar enumerator or
            label. For example, the numbers given to the items of a numbered list may be recorded
            with the <att>n</att> attribute; this would make it possible to record errors in the
            numeration of the original, as in this list of chapters, transcribed from a faulty
            original in which the number 10 is used twice, and 11 is omitted: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAid-egXML-kz'
          >
            <list rend='numbered'>
              <item n='1'>About These Guidelines</item>
              <item n='2'>A Gentle Introduction to XML</item>
              <item n='9'>Verse</item>
              <item n='10'>Drama</item>
              <item n='10'>Spoken Materials </item>
              <item n='12'>Dictionaries</item>
            </list>
          </egXML> The <att>n</att> attribute may also be used to record non-unique names
            associated with elements in a text, possibly together with a unique identifier as in the
            following example: <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAid-egXML-xf' source='#UND'>
            <div type='book' n='one' xml:id='TXT0101'>
              <!-- ... -->
              <div type='stanza' n='xlii'>
                <!-- ... -->
              </div>
            </div>
          </egXML>
          </p>
          <p>As noted above there is no requirement to record a value for either the
              <att>xml:id</att> or the <att>n</att> attribute. Any XML processor can identify the
            sequential position of one element within another in an XML document without any
            additional tagging. An encoding in which each line of a long poem is explicitly labelled
            with its numerical sequence such as the following <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAid-egXML-tg'
            xml:lang='und'
            source='#UND'
          >
            <l n='1'>
              <!-- ... -->
            </l>
            <l n='2'>
              <!-- ... -->
            </l>
            <l n='3'>
              <!-- ... -->
            </l>
            <!-- ... -->
            <l n='100'>
              <!-- ... -->
            </l>
          </egXML> is therefore probably redundant.</p>
        </div>
        <div xml:id='STGAla'>
          <head>Language Indicators</head>
          <p>The <att>xml:lang</att> attribute indicates the natural language and writing system
            applicable to the content of a given element. If it is not specified, the value is
            inherited from that of the immediately enclosing element. As a rule, therefore, it is
            simplest to specify the base language of the text on the <gi>TEI</gi> element, and allow
            most elements to take the default value for <att>xml:lang</att>; the language of an
            element then need be explicitly specified only for elements in languages other than the
            base language. For this reason, it is recommended practice to supply a default value for
            the <att>xml:lang</att> attribute, either on the <gi>TEI</gi> root element, or on both
            the <gi>teiHeader</gi> and the <gi>text</gi> element. The latter is appropriate in the
            not uncommon case where the text element in a TEI document uses a different default
            language from that of the TEI header attached to it. Other language shifts in the source
            should be explicitly identified by use of the <att>xml:lang</att> attribute on an
            element at an appropriate level wherever possible. </p>
          <p>In the following example schematic, an English language TEI header is attached to an
            English language text: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-eq'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI xml:lang='en'>
              <teiHeader>
                <!-- ... -->
              </teiHeader>
              <text>
                <!-- ... -->
              </text>
            </TEI>
          </egXML>
          </p>
          <p>The same effect would be obtained by specifying the default language for both header
            and text: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-sr'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI>
              <teiHeader xml:lang='en'>
                <!-- ... -->
              </teiHeader>
              <text xml:lang='en'>
                <!-- ... -->
              </text>
            </TEI>
          </egXML>
          </p>
          <p>The latter approach is necessary in the case where the two differ: for example, where
            an English language header is applied to a French text: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-nh'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI>
              <teiHeader xml:lang='en'>
                <!-- ... -->
              </teiHeader>
              <text xml:lang='fr'>
                <!-- ... -->
              </text>
            </TEI>
          </egXML>
          </p>
          <p>The same principle applies at any hierarchic level. In the following example, the
            default language of the text is French, but one section of it is in German: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-uf'
            xml:lang='und'
            valid='feasible'
            source='#UND'
          >
            <TEI>
              <teiHeader xml:lang='en'>
                <!-- ... -->
              </teiHeader>
              <text xml:lang='fr'>
                <body>
                  <div>
                    <!-- chapter one is in French -->
                  </div>
                  <div xml:lang='de'>
                    <!-- chapter two is in German -->
                  </div>
                  <div>
                    <!-- chapter three is French -->
                  </div>
                  <!-- ... -->
                </body>
              </text>
            </TEI>
          </egXML>
          </p>
          <p>Similarly, in the following example the <att>xml:lang</att> attribute on the
              <gi>term</gi> element allows us to record the fact that the technical terms used are
            Latin rather than English; no <att>xml:lang</att> attribute is needed on the <gi>q</gi>
            element, by contrast, because it is in the same language as its parent. <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAla-egXML-qi'
            source='#STGA-eg-10'
          >
            <p xml:lang='en'>The
                constitution declares <q>that no bill of attainder or <term xml:lang='la'>ex post
                    facto</term> law shall be passed.</q> ...</p>
          </egXML>
          </p>
          <p>Note that in cases where it is advisable or necessary to identify the language of the
            text that is pointed at, the (non-global) attribute <att>targetLang</att> should be
            used, for example in <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAla-egXML-kd' source='#UND'>
            <ptr target='../rêve_CA.xml' targetLang='fr' />
          </egXML> the pointer references text written in French.</p>
          <p>The values used for the <att>xml:lang</att> and <att>targetLang</att> attributes must
            be constructed in a particular way, using values from standard lists. See further <ptr
            target='#CHSH'
          />.</p>
          <p>Additional information about a particular language may be supplied in the
              <gi>language</gi> element within the header (see section <ptr target='#HD41' />).</p>
        </div>
        <div xml:id='STGAre'>
          <head>Rendition Indicators</head>
          <p>The <att>rend</att>, <att>rendition</att>, and <att>style</att> attributes are all used
            to give information about the physical presentation of the text in the source. In the
            following example, <att>rend</att> is used to indicate that both the emphasized word and
            the proper name are printed in italics: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAre-egXML-ll'
            source='#STGA-eg-11'
          >
            <p> ... Their motives <emph rend='italics'>might</emph> be pure
                and pious; but he was equally alarmed by his knowledge of the ambitious <name
              rend='italics'
            >Bohemond</name>, and his ignorance of the Transalpine chiefs:
                ...</p>
          </egXML> The same effect might be achieved using the <att>style</att>
            attribute, as follows: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAre-egXML-pn'
            source='#STGA-eg-11'
          >
            <p> ... Their motives <emph
              style='font-style: italic'
            >might</emph> be pure and pious; but he was equally alarmed by his knowledge of
                the ambitious <name style='font-style: italic'>Bohemond</name>, and his ignorance of
                the Transalpine chiefs: ...</p>
          </egXML> If all or most <gi>emph</gi> and
              <gi>name</gi> elements are rendered in the text by italics, it will be more convenient
            to register that fact in the TEI header once and for all (using the <gi>rendition</gi>
            element discussed below) and specify a <att>rend</att> or <att>style</att> value only
            for any elements which deviate from the stated rendition. </p>
          <p>The main difference between <att>rend</att> attribute and <att>style</att> is that the
            value used for the former may contain one or more tokens from any vocabulary devised by
            the encoder, separated by space characters, whereas the value used for the latter must
            be a single string taken from a formally-defined style definition language such as CSS.
            The <att>rend</att> attribute values are sequence-indeterminate set of
            whitespace-separated tokens, whereas <att>style</att> values allow whitespace and
            sequence relationships as part of the formally-defined style definition language.</p>
          <p>The <gi>rendition</gi> element defined in <ptr target='#HD57' /> may be used to hold
            repeatedly-used format descriptions. A <gi>rendition</gi> element can then be associated
            with any element, either by default, or by means of the global <att>rendition</att>
            attribute. For example: <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAre-egXML-xs'>
            <tagsDecl>
              <!-- define italic style using CSS, selecting it as default for emph and hi elements -->
              <rendition xml:id='IT' scheme='css' selector='emph, hi'>font-style: italic;</rendition>
              <!-- define a serif font family, selecting it as default for the text element -->
              <rendition xml:id='FontRoman' scheme='css' selector='text'>font-family: serif;</rendition>
            </tagsDecl>
            <!-- ... -->
            <text>
              <body>
                <div>
                  <p rendition='#IT'>
                    <!-- this paragraph uses the seriffed font, but is in italic-->
                  </p>
                  <p>
                    <!-- this paragraph uses the seriffed font, but is not in italic -->
                  </p>
                </div>
              </body>
            </text>
          </egXML>
          </p>
          <p>The <att>rendition</att> attribute always points to one or more <gi>rendition</gi>
            elements, each of which defines some aspect of the rendering or appearance of the text
            in its original form. These details may most conveniently be described using a formal
            style definition language, such as CSS (<ptr target='#CSS1' />) or XSL-FO (<ptr
            target='#XSL11'
          />); in some other formal language developed for a specific project; or
            even informally in running prose. Although languages such as CSS and XSL-FO are
            generally used to describe document output to screen or print, they nonetheless provide
            formal and precise mechanisms for describing the appearance of source documents,
            especially print documents, but also many aspects of manuscript documents. For example,
            both CSS and XSL-FO provide mechanisms for describing typefaces, weight, and styles;
            character and line spacing; and so on.</p>
          <p>As noted above, the <att>style</att> attribute is provided for encoders wishing to
            describe the appearance of individual source elements using a language such as CSS
            directly rather than by reference to a <gi>rendition</gi> element. Its value may be any
            expression in the chosen formal style definition language. </p>
          <p>Formal definition languages such as CSS typically identity a series of
              <term>properties</term> (such as font-style or margin-left) for which
              <term>values</term> are specified. A sequence of such property-value pairs makes up a
            stylesheet. The TEI uses such languages simply to describe the appearance of a source
            document, rather than to control how it should be formatted. </p>
          <p>In the TEI scheme, it is possible to supply information about the appearance of
            elements within a source document in the following distinct ways: <list rend='numbered'>
            <item>One or more properties may be specified as the
            default for a set of elements (based on an external
            scheme, by default CSS), using <gi>rendition</gi> elements
            and their <att>selector</att> attributes;</item>
            <item>One or more properties may be specified for individual element occurrences,
                using the <att>rend</att> attribute with any convenient set of one or more
                sequence-indeterminate tokens; </item>
            <item>One or more properties may be specified for individual element occurrences,
                using the <att>rendition</att> attribute to point to <gi>rendition</gi> elements; </item>
            <item>One or more properties may be supplied explicitly for individual element
                occurrences, using the <att>style</att> attribute. </item>
          </list>
          </p>
          <p>If the same property is specified in more than one of the above ways, the one with the
            highest number in the list above is understood to be applicable. The resulting
            properties from each way are then combined to provide the full set of property-value
            pairs applicable to the given element, and (by default) to all of its children. </p>
          <p>For simplicity of processing, the same formal style definition should be used
            throughout; however, the architecture does permit this to be varied, by using the
              <att>scheme</att> attribute to indicate a different language for one or more
              <gi>rendition</gi> elements. Care should be taken to ensure that such values can be
            meaningfully combined. Similar considerations apply to the use of the <att>rend</att>
            attribute, if this is used in combination with either <att>rendition</att> or
              <att>style</att>. </p>
          <p>Note that these TEI attributes always describe the rendition or appearance of the
            source document, <emph>not</emph> intended output renditions, although often the two may
            be closely related. </p>
        </div>

        <div xml:id='STGAso'>
          <head>Sources, certainty, and responsibility</head>
          <p>The <att>source</att> attribute is used to indicate the source of an element and its content, for example 
            by pointing to a bibliographic citation for a quotation to indicate the source from which it derives.  The target of the
            pointer may be an entry in a bibliographic list of some kind, or a pointer to a digital version of the source itself. </p>

          <p>As with other TEI pointers, the value of this attribute
            is expressed as any form of URI, for example an absolute
            URL, a relative URL, or a private scheme URI that is
            expanded to a relative or absolute URL as documented in a
            <gi>prefixDef</gi>. In the following typical example a
            relative <soCalled>bare name</soCalled> URL value is used
            to point to a <gi>bibl</gi> elsewhere in the bibliography
            of the document which contains a bibliographic source for
            the quotation itself:
              <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-yt'>
            <p>
              <!-- ... -->
              <quote source='#chicago-15_ed'>Grammatical theories 
                    are in flux, and the more we learn, the less we 
                    seem to know.</quote>
              <!-- ... -->
            </p>
            <!-- ... -->
            <bibl xml:id='chicago-15_ed'><title level='m'>The Chicago Manual of Style</title>, 
                  <edition>15th edition</edition>. 
                  <pubPlace>Chicago</pubPlace>: 
                  <publisher>University of Chicago Press</publisher> 
                  (<date>2003</date>), 
                  <biblScope unit='page'>p.147</biblScope>.
                </bibl>
          </egXML></p>
          <p>
                Alternatively, the quotation might be directly linked to the online edition of this source using a full URI :            
                <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-vc'>
            <p>
              <!-- ... -->
              <quote source='http://www.chicagomanualofstyle.org/15/ch05/ch05_sec002.html'>Grammatical theories 
                      are in flux, and the more we learn, the less we 
                      seem to know.</quote>
              <!-- ... -->
            </p>
          </egXML>
              <!-- sadly there's a paywall here but the URI is valid -->
              </p>
          <p>The <att>source</att> attribute is
            also used on schema documentation elements such as <gi>schemaSpec</gi> or <gi>elementRef</gi> to indicate
            the location from which declarations for the components being defined may 
            be obtained by an ODD processor. For example, a customization wishing to include the <gi
          >p</gi> element specifically as it was in version 2.0.1 of TEI P5 would indicate the source for this on an <gi
          >elementRef</gi> element like
            the following:
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-qw' source='#UND'>
            <elementRef key='p' source='tei:2.0.1' />
          </egXML>
            Here the value of the <att>source</att> attribute is provided using  
            private URI syntax, using a short cut predefined for the TEI Guidelines. More generally, an ODD customization can
            point to a URI from which a compiled version of any ODD can be downloaded. The above shortcut is equivalent to
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-bt' source='#UND'>
            <elementRef key='p' source='http://www.tei-c.org/Vault/P5/2.0.1/xml/tei/odd/p5subset.xml' />
          </egXML>  
            Elements such as <gi>moduleRef</gi> or <gi>elementRef</gi> can use the <att
          >source</att> attribute in this way to
            point to any previously compiled  set of TEI ODD specifications which are to be included in a schema,  as further 
            discussed in section <ptr target='#TDbuild' />       </p>

          <p>The <att>cert</att> attribute provides a method of indicating the encoder's certainty 
           concerning an intervention or interpretation represented by the markup. It is typically used where
           the encoder wishes to supply one or more possible corrections to a text, indicating the
           certainty they wish to attach to each, as in the following example:
       
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-zx' source='#pythonBrian'>
              Blessed are the <choice>
            <sic>cheesemakers</sic>
            <corr cert='high'>peacemakers</corr>
            <corr cert='low'>placemakers</corr>
          </choice>: 
for they shall be called the children of God.</egXML>
          The <att>cert</att> attribute will usually, as here, characterize the degree of certainty simply as <val
          >high</val>, <val>medium</val> or <val>low</val>. 
            In situations where a more detailed or nuanced indication is required, it can instead supply a probability value between <val
          >0</val> (minimal
            probability) and <val
          >1</val> (maximal probability). Other more sophisticated mechanisms are discussed in chapter <ptr
            target='#CE'
          />.
          </p>
          <p>The <att
          >resp</att> attribute is used to indicate the person or organization considered responsible  for some aspects
            of the information encoded by an element. For example, the preceding example might be revised as follows to indicate the editors responsible
            for the two corrections:
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-at' source='#pythonBrian'>
            ... <corr cert='high' resp='#ed1'>peacemakers</corr>
              <corr cert='low' resp='#ed2'>placemakers</corr>...</egXML>
            When a more detailed or nuanced representation of responsibility is required, it is recommended that the element
            indicated by the <att>resp</att> attribute should not be a generic agent (for example a <gi
          >person</gi> or <gi>org</gi>) 
            but a more precise element such as <gi>respStmt</gi>, <gi>author</gi>, or <gi
          >editor</gi> which can document the 
            exact role played by the agent. In the following example, we indicate that the correction of <val
          >n</val> to <val>u</val>
            was made by a particular named transcriber:
            <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='STGAso-egXML-xh' source='#TAYLOR'>
            <!-- in the <text> ... -->
            <lg>
              <!-- ... -->
              <l>Punkes, Panders, baſe extortionizing 
                  sla<choice>
                <sic>n</sic>
                <corr resp='#JENSJ'>u</corr>
              </choice>es,</l>
              <!-- ... -->
            </lg>
            <!-- in the <teiHeader> ... -->
            <!-- ... -->
            <respStmt xml:id='JENSJ'>
              <resp>Transcriber</resp>
              <name>Janelle Jenstad</name>
            </respStmt>
          </egXML>
            Pointing to multiple <gi
          >respStmt</gi>s allows the encoder to specify clearly each of the roles played in part of a TEI file (creating, transcribing, encoding, editing, proofing etc.). 
           If appropriate, the <gi>name</gi> element inside a <gi
          >respStmt</gi> may also be associated with a more detailed <gi>person</gi>
            or <gi>org</gi> element using methods discussed in chapter <ptr target='#ND' />.</p>
        </div>

        <div xml:id='STGAba'>
          <head>Evaluation of Links</head>
          <p>Several TEI elements carry attributes whose values are defined as <code>anyURI</code>,
            meaning that such attributes supply a link or pointer, typically expressed as a URL.
            Like other XML applications, the TEI allows use of a special attribute to set the
            context within which relative URLs are to be evaluated. The global attribute
              <att>xml:base</att> is defined as part of the XML specification and belongs to the XML
            namespace rather than the TEI namespace. We do not describe it in detail here: reference
            information about <att>xml:base</att> is provided by <ptr target='#XMLBASE' />
          </p>
          <p>In essence <att>xml:base</att> is used to set a context for all relative URLs within
            the scope of the element on which it is specified. For example: <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAba-egXML-fd'
            source='#UND'
          >
            <body>
              <div xml:base='http://www.example.org/somewhere.xml'>
                <p>
                  <!--... -->
                  <ptr target='elsewhere.xml' />
                  <!--... -->
                </p>
              </div>
              <div>
                <p>
                  <!--... -->
                  <ptr target='elsewhere.xml' />
                  <!--... -->
                </p>
              </div>
            </body>
          </egXML>The first <gi>ptr</gi> element here is within the scope of a
              <gi>div</gi> which supplies a value for <att>xml:base</att>; its target is therefore
            to be found at <code>http://www.example.org/elsewhere.xml</code>. The second
              <gi>ptr</gi>, however, is within the scope of a <gi>div</gi> which does not change the
            default context, and its target is therefore a document in the same directory as the current
            document. </p>
          <p>The <att>xml:base</att> attribute is intended to enable the stable resolution of
            relative URIs in a document after that document's context may have changed (for example as a
            result of being embedded in another document via XInclude). Setting the <att>xml:base</att>
            simply as a way to allow encoders to write shorter URIs is not recommended. In
            particular, <att>xml:base</att> may cause ambiguity as to the referent of same-document
            references in the form <code>#id</code> (where <code>id</code> is an <att>xml:id</att>).
            <ref target='https://tools.ietf.org/html/rfc3986#section-4.4'>RFC 3986</ref> states that
            URIs of this type should not result in the loading of a different document. The RFC
            therefore assumes that such references are internal to the document in which they are located. 
            Using <att>xml:base</att> to denote arbitrary external bases while also using same-document 
            references may mean that software agents deal with these links in unexpected and
            inconsistent ways. Further discussion of this attribute and its effect on TEI linking methods 
            is provided in chapter <ptr target='#SA' />. </p>
        </div>
        <div xml:id='STGAxs'>
          <head>XML Whitespace</head>
          <p>The global attribute <att>xml:space</att> provides a mechanism for indicating to
            systems processing an XML file how they should treat whitespace, that is, any sequences
            of consecutive tab (#x09), space (#x20), carriage return (#x0D) or linefeed (#x0A)
            characters. Like <att>xml:id</att> this attribute is defined as part of the XML
            specification and belongs to the XML namespace rather than the TEI namespace. Complete
            information about this attribute is provided by <ref
            target='https://www.w3.org/TR/REC-xml/#sec-white-space'
          >section 2.10 of the XML
              Specification</ref>; here we provide a summary of how its use affects users of the TEI
            scheme.</p>
          <p>The <att>xml:space</att> attribute has only two permitted values: <val>preserve</val>
            and <val>default</val>. The first indicates that whitespace in a text node—every
            carriage return, every tab, etc.—should be maintained as is when the document is
            processed. The second (which is implied when the attribute is not supplied), indicates
            that whitespace should be handled <soCalled>as appropriate</soCalled>. Exactly what is
            deemed appropriate is left unspecified by the XML Recommendation. </p>
          <p>These Guidelines assume one of two different ways of processing whitespace will apply
            in a given case, depending on an element's content model. For an element that can
            contain only other elements with no intervening non-whitespace characters, whitespace is
            considered to have no semantic significance, and should therefore be discarded by a
            processor. For example, in a <gi>choice</gi> element, such as <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAxs-egXML-yq'
          >
            <choice>
              <sic>1724</sic>
              <corr>1728</corr>
            </choice>
          </egXML> since non-whitespace text is not permitted between the <gi>choice</gi>
            start-tag and the <gi>sic</gi> tags or between the <gi>sic</gi> and <gi>corr</gi> tags,
            any whitespace found there has no significance and can be ignored completely by a
            processor.</p>
          <p>Similarly, the <gi>address</gi> element has a content model containing only elements:
            any punctuation or whitespace required between the lines of an address must therefore be
            supplied by the processor, as any whitespace present in the input document will be
            ignored. </p>
          <p>Elements with content models of this type are comparatively unusual in the TEI: a list
            of them is provided in the TEI release file <ident
            type='file'
          >stripspace.xsl.model</ident>, formatted there for use as an <gi>xsl:strip-space</gi>
            command for XSL stylesheets.</p>
          <p>Most TEI elements permit what is known as mixed-content: that is, they can contain both
            text and other elements. Here the assumption of these Guidelines is that whitespace will
            be normalized. This means that all space, carriage return, linefeed, and tab characters
            are converted into spaces, all consecutive spaces are then deleted and replaced by one
            space, and then space immediately after a start-tag or immediately before an end-tag is
            deleted. The result is that this encoding, <egXML
            xmlns='http://www.tei-c.org/ns/Examples'
            xml:id='STGAxs-egXML-co'
          >
            <persName>
                <forename>Edward</forename>
                <forename>George</forename>
                <surname type='linked'>Bulwer-Lytton</surname>, <roleName>Baron Lytton of
                    <placeName>Knebworth</placeName>
                </roleName>
              </persName>
          </egXML> would be rendered as <q>Edward George Bulwer-Lytton, Baron Lytton of
              Knebworth</q>. The space before his name has been removed, a space is included between
            his forenames, the comma is preserved, and the newlines within his name have all been
            removed. </p>
          <!--
<p>The <gi>persName</gi> element is a mixed-content element; punctuation
such as the
comma in the above example lies outside any of the child elements. The
<gi>address</gi> element, on the other hand, is like <gi>list</gi> and
<gi>choice</gi>, a
structured element. (These three are included in stripspace.xsl.model.) No
punctuation is allowed outside the elements within <gi>address</gi>, and
the
presumed processing behavior is that any space between its components will
get removed. An application processing an <gi>address</gi> element is then
responsible for adding any necessary space or punctuation between the
components of the address. Treating a structured element as a
mixed-content
one, or vice versa, should be done with care. </p>
-->
          <p>If the default treatment described above is not appropriate for a mixed content
            element, the processing required may be described in the <gi>encodingDesc</gi> element
            of the TEI header, but generic XML processing tools may not take note of this. </p>
          <p>Alternatively, the <att>xml:space</att> attribute may be supplied with a value of
              <val>preserve</val> in order to indicate that every space, tab, carriage return and
            linefeed character found within that element in the document being processed is
            significant. Typically, the result of that processing will be to retain the whitespace
            characters in the output. Thus if the above example began <tag>persName
              xml:space="preserve"</tag>, the resulting text would most likely be rendered over five
            lines, indented, and with a blank line following. </p>
          <p>The <code>xml:space="preserve"</code> attribute is rarely used in TEI documents because
            such layout features are generally captured with less risk and more precision by using
            native TEI elements such as <gi>lb</gi> or <gi>space</gi>, or by using the renditional
            attributes described in section <ptr target='#STGAre' />.</p>
        </div>
        <div xml:id='STGAothers'>
          <head>Other Globally Available Attributes</head>
          <p>The following table lists for convenience other potentially available global attributes.
           The table specifies the name of the attribute class providing the attributes concerned, the module which must
           be included in a schema if the attributes are to be made available, and the section of these Guidelines
           where the class is discussed.
           <table xml:id='STGAothers-table-te'>
            <row role='label'>
              <cell>class name</cell>
              <cell>module name</cell>
              <cell>see further</cell>
            </row>
            <row>
              <cell>att.global.linking</cell>
              <cell>linking</cell>
              <cell>
                <ptr target='#SA' />
              </cell>
            </row>
            <row>
              <cell>att.global.analytic</cell>
              <cell>analysis</cell>
              <cell>
                <ptr target='#AI' />
              </cell>
            </row>
            <row>
              <cell>att.global.facs</cell>
              <cell>transcr</cell>
              <cell>
                <ptr target='#PHFAX' />
              </cell>
            </row>
            <row>
              <cell>att.global.change</cell>
              <cell>transcr</cell>
              <cell>
                <ptr target='#PH-changes' />
              </cell>
            </row>
          </table>
         </p>
          <specGrp xml:id='DSTECAT' n='Attribute classes'>
            <!--
                This specification group should contain all the
                attribute class specifications that are part of the
                "tei" module.

                The only true requirement is that the specification of
                a class (call it B) that is a member of another class
                (call it A) must be specified _after_ the class of
                which it is a member. That is, A must come before B.

                But we would like the list to be as readable as
                possible. Thus we specify the classes that are NOT
                members of another class first, in set 1. Then, in set
                2, we specify those classes that are a member of a
                class in set 1. Then, in set 3, we specify those that
                are a member of a class in set 2. (We have not needed
                a set 4 yet, but might someday.)

                Within each set classes are specified in alpahabetic
                order.
            -->

            <!-- set 1: those attr classes that are not members of another attr class -->
            <xi:include href='../../Specs/att.anchoring.xml' />

            <xi:include href='../../Specs/att.ascribed.xml' />
            <xi:include href='../../Specs/att.breaking.xml' />
            <xi:include href='../../Specs/att.cReferencing.xml' />
            <xi:include href='../../Specs/att.canonical.xml' />
            <xi:include href='../../Specs/att.citing.xml' />
            <xi:include href='../../Specs/att.cmc.xml' />
            <xi:include href='../../Specs/att.datable.custom.xml' />
            <xi:include href='../../Specs/att.datable.w3c.xml' />
            <xi:include href='../../Specs/att.datcat.xml' />
            <xi:include href='../../Specs/att.declarable.xml' />
            <xi:include href='../../Specs/att.declaring.xml' />
            <xi:include href='../../Specs/att.docStatus.xml' />
            <xi:include href='../../Specs/att.duration.w3c.xml' />
            <xi:include href='../../Specs/att.editLike.xml' />
            <xi:include href='../../Specs/att.edition.xml' />
            <xi:include href='../../Specs/att.fragmentable.xml' />
            <xi:include href='../../Specs/att.global.rendition.xml' />
            <xi:include href='../../Specs/att.global.responsibility.xml' />
            <xi:include href='../../Specs/att.global.source.xml' />
            <xi:include href='../../Specs/att.indentation.xml' />
            <xi:include href='../../Specs/att.internetMedia.xml' />
            <xi:include href='../../Specs/att.interpLike.xml' />
            <xi:include href='../../Specs/att.measurement.xml' />
            <xi:include href='../../Specs/att.milestoneUnit.xml' />
            <xi:include href='../../Specs/att.notated.xml' />
            <xi:include href='../../Specs/att.placement.xml' />
            <xi:include href='../../Specs/att.pointing.xml' />
            <xi:include href='../../Specs/att.ranging.xml' />
            <xi:include href='../../Specs/att.resourced.xml' />
            <xi:include href='../../Specs/att.scope.xml' />
            <xi:include href='../../Specs/att.scoping.xml' />
            <xi:include href='../../Specs/att.sortable.xml' />
            <xi:include href='../../Specs/att.spanning.xml' />
            <xi:include href='../../Specs/att.styleDef.xml' />
            <xi:include href='../../Specs/att.tableDecoration.xml' />
            <xi:include href='../../Specs/att.typed.xml' />
            <xi:include href='../../Specs/att.written.xml' />
            <!-- set 2: attr classes that are a member of a class that is not itself
                 a member of another attr class, and thus is listed above -->
            <xi:include href='../../Specs/att.ascribed.directed.xml' />
            <xi:include href='../../Specs/att.datable.xml' />
            <xi:include href='../../Specs/att.dimensions.xml' />
            <xi:include href='../../Specs/att.divLike.xml' />
            <xi:include href='../../Specs/att.duration.xml' />
            <xi:include href='../../Specs/att.global.xml' />
            <xi:include href='../../Specs/att.handFeatures.xml' />
            <xi:include href='../../Specs/att.media.xml' />
            <xi:include href='../../Specs/att.naming.xml' />
            <xi:include href='../../Specs/att.pointing.group.xml' />
            <xi:include href='../../Specs/att.segLike.xml' />
            <xi:include href='../../Specs/att.transcriptional.xml' />
            <!-- set 3: attr classes that are a member of a class in set 2 -->
            <xi:include href='../../Specs/att.damaged.xml' />
            <xi:include href='../../Specs/att.timed.xml' />
          </specGrp>
        </div>
      </div>
    </div>
    <div type='div2' xml:id='STECCM'>
      <head>Model Classes</head>
      <p>As noted above, the members of a given TEI model class share the property that they can all
        appear in the same location within a document. Wherever possible, the content model of a TEI
        element is expressed not directly in terms of specific elements, but indirectly in terms of
        particular model classes. This makes content models simpler and more consistent; it also
        makes them much easier to understand and to modify.</p>
      <p>Like attribute classes, model classes may have subclasses or superclasses. Just as elements
        inherit from a class the ability to appear in certain locations of a document (wherever the
        class can appear), so all members of a subclass inherit the ability to appear wherever any
        superclass can appear. To some extent, the class system thus provides a way of reducing the
        whole TEI galaxy of elements into a tidy hierarchy. This is however not entirely the
        case.</p>
      <p>In fact, the nature of a given class of elements can be considered along two dimensions: as
        noted, it defines a set of places where the class members are permitted within the document
        hierarchy; it also implies a semantic grouping of some kind. For example, the very large
        class of elements which can appear within a paragraph comprises a number of other classes,
        all of which have the same structural property, but which differ in their field of
        application. Some are related to highlighting, while others relate to names or places, and
        so on. In some cases, the <soCalled>set of places where class members are
          permitted</soCalled> is very constrained: it may just be within one specific element, or
        one class of element, for example. In other cases, elements may be permitted to appear in
        very many places, or in more than one such set of places.</p>
      <p>These factors are reflected in the way that model classes are named. If a model class has a
        name containing <val>part</val>, such as <ident type='class'>model.divPart</ident> or <ident
        type='class'
      >model.biblPart</ident> then it is primarily defined in terms of its
        structural location. For example, those elements (or classes of element) which appear as
        content of a <gi>div</gi> constitute the <ident type='class'>model.divPart</ident> class;
        those which appear as content of a <gi>bibl</gi> constitute the <ident
        type='class'
      >model.biblPart</ident> class. If, however, a model class has a name containing
          <val>like</val>, such as <ident type='class'>model.biblLike</ident> or <ident
        type='class'
      >model.nameLike</ident>, the implication is that its members all have some additional
        semantic property in common, for example containing a bibliographic description, or
        containing some form of name, respectively. These semantically-motivated classes often
        provide a useful way of dividing up large structurally-motivated classes: for example, the
        very general structural class <ident type='class'>model.pPart.data</ident> (<soCalled>data
          elements that form part of a paragraph</soCalled>) has four semantically-motivated member
        classes (<ident type='class'>model.addressLike</ident>, <ident type='class'>model.dateLike</ident>, <ident
        type='class'
      >model.measureLike</ident>, and <ident
        type='class'
      >model.nameLike</ident>), the last of these being itself a superclass with
        several members.</p>
      <p>Although most classes are defined by the <ident type='module'>tei</ident> infrastructure
        module, a class cannot be populated unless some other specific module is included in a
        schema, since element declarations are contained by modules. Classes are not declared
          <soCalled>top down</soCalled>, but instead gain their members as a consequence of
        individual elements' declaration of their membership. The same class may therefore contain
        different members, depending on which modules are active. Consequently, the content model of
        a given element (being expressed in terms of model classes) may differ depending on which
        modules are active. </p>
      <p>Some classes contain only a single member, even when all modules are loaded. One reason for
        declaring such a class is to make it easier for a customization to add new member elements
        in a specific place, particularly in areas where the TEI does not make fully elaborated
        proposals. For example, the TEI class <ident type='class'>model.rdgLike</ident>, initially
        empty, is expanded by the <ident type='module'>textcrit</ident> module to include just the
        TEI <gi>rdg</gi> element. A project wishing to add an alternative way of structuring
        text-critical information could do so by defining their own elements and adding it to this
        class.</p>
      <p>Another reason for declaring single-member classes is where the class members are not
        needed in all documents, but appear in the same place as elements which are very frequently
        required. For example, the specialized element <gi>g</gi> used to represent a non-Unicode
        character or glyph is provided as the only member of the <ident
        type='class'
      >model.gLike</ident> class when the <ident type='module'>gaiji</ident> module is added to
        a schema. References to this class are included in almost every content model, since if it
        is used at all the <gi>g</gi> must be available wherever text is available; however these
        references have no effect unless the gaiji module is loaded.</p>
      <p>At the other end of the scale, a few of the classes predefined by the tei module are
        subsequently populated with very many members. For example, the class <ident
        type='class'
      >model.pPart.edit</ident> groups all the classes of element for simple editorial
        correction and transcription which can appear within a <gi>p</gi> or paragraph element. The
          <ident type='module'>core</ident> module alone adds more than fifty elements to this
        class; the <ident type='module'>namesdates</ident> module adds another twenty, as does the
          <ident type='module'>tagdocs</ident> module. Since the <gi>p</gi> element is one of the
        basic building blocks of a TEI document it is not surprising that each module will need to
        add elements to it. The class system here provides a very convenient way of controlling the
        resulting complexity. Typically, elements are not added directly to these very general
        classes, but via some intermediate semantically-motivated class. </p>
      <p>Just as there are a few classes which have a single member, so there are some classes which
        are used only once in the TEI architecture. These classes, which have no superclass and
        therefore do not fit into the class hierarchy defined here, are a convenient way of
        maintaining elements which are highly structured internally, but which appear from the
        outside to be uniform objects like others at the same level.<note place='bottom'>In former
          editions of these Guidelines, such elements were known metaphorically as
            <soCalled>crystals</soCalled>.</note> Members of such classes can only ever appear
        within one element, or one class of elements. For example, the class <ident
        type='class'
      >model.addrPart</ident> is used only to express the content model for the element
          <gi>address</gi>; it references some other classes of elements, which can appear
        elsewhere, and also some elements which can only appear inside an address.</p>
      <div xml:id='STBTC'>
        <head>Informal Element Classifications </head>
        <p>Most TEI elements may also be informally classified as belonging to one of the following
          groupings: <list type='gloss'>
          <label>
            <term>divisions</term>
          </label>
          <item>high level, possibly self-nesting, major divisions of texts. These elements
              populate such classes as <ident type='class'>model.divLike</ident> or <ident
            type='class'
          >model.div1Like</ident>, and typically form the largest component units
              of a text. </item>
          <label>
            <term>chunks</term>
          </label>
          <item>elements such as paragraphs and other paragraph-level elements, which can appear
              directly within texts or within divisions of them, but not (usually) within other
              chunks. These elements populate the class <ident type='class'>model.divPart</ident>,
              either directly or by means of other classes such as <ident
            type='class'
          >model.pLike</ident> (paragraph-like elements), <ident type='class'>model.entryLike</ident>, etc.</item>
          <label>
            <term>phrase-level elements</term>
          </label>
          <item>elements such as highlighted phrases, book titles, or editorial corrections which
              can occur only within chunks, but not between them (and thus cannot appear directly
              within a division). These elements populate the class <ident type='class'>model.phrase</ident>.<note
            place='bottom'
          >Note that in this context,
                  <term>phrase</term> means any string of characters, and can apply to individual
                words, parts of words, and groups of words indifferently; it does not refer only to
                linguistically-motivated phrasal units. This may cause confusion for readers
                accustomed to applying the word in a more restrictive sense.</note></item>
        </list>
        </p>
        <p>The TEI also identifies two further groupings derived from these three: <list type='gloss'>
          <label>
            <term>inter-level elements</term>
          </label>
          <item>elements such as lists, notes, quotations, etc. which can appear either between
              chunks (as children of a <gi>div</gi>) or within them; these elements populate the
              class <ident type='class'>model.inter</ident>. Note that this class is not a superset
              of the <ident type='class'>model.phrase</ident> and <ident
            type='class'
          >model.divPart</ident> classes but rather a distinct grouping of elements which are
              both chunk-like and phrase-like. However, the classes <ident type='class'>model.phrase</ident>, <ident
            type='class'
          >model.pLike</ident>, and <ident type='class'>model.inter</ident> are all disjoint.</item>
          <label>
            <term>components</term>
          </label>
          <item>elements which can appear directly within texts or text divisions; this is a
              combination of the inter- and chunk- level elements defined above. These elements
              populate the class <ident type='class'>model.common</ident>, which is defined as a
              superset of the classes <ident type='class'>model.divPart</ident>, <ident
            type='class'
          >model.inter</ident>, and (when the dictionary module is included in a schema)
                <ident type='class'>model.entryLike</ident>.</item>
        </list> Broadly speaking, the front, body, and back of a text each comprises a series of
          components, optionally grouped into divisions. </p>
        <p>As noted above, some elements do not belong to any model class, and some model classes
          are not readily associated with any of the above informal groupings. However, over
          two-thirds of the <?insert totalElements?> elements defined in the present edition of
          these Guidelines are classified in this way, and future editions of these recommendations
          will extend and develop this classification scheme.</p>
        <p>A complete alphabetical list of all model classes is provided in <ptr target='#REF-CLASSES-MODEL' />.</p>
        <!-- all model class declarations: nb order is critical -->
        <!-- inline things -->
        <xi:include href='../../Specs/model.nameLike.agent.xml' />
        <xi:include href='../../Specs/model.segLike.xml' />
        <xi:include href='../../Specs/model.hiLike.xml' />
        <xi:include href='../../Specs/model.emphLike.xml' />
        <xi:include href='../../Specs/model.highlighted.xml' />
        <xi:include href='../../Specs/model.dateLike.xml' />
        <xi:include href='../../Specs/model.dimLike.xml' />
        <xi:include href='../../Specs/model.measureLike.xml' />
        <xi:include href='../../Specs/model.egLike.xml' />
        <xi:include href='../../Specs/model.graphicLike.xml' />
        <xi:include href='../../Specs/model.offsetLike.xml' />
        <xi:include href='../../Specs/model.pPart.msdesc.xml' />
        <xi:include href='../../Specs/model.pPart.editorial.xml' />
        <xi:include href='../../Specs/model.pPart.transcriptional.xml' />
        <xi:include href='../../Specs/model.pPart.edit.xml' />
        <xi:include href='../../Specs/model.linePart.xml' />
        <xi:include href='../../Specs/model.ptrLike.xml' />
        <xi:include href='../../Specs/model.lPart.xml' />
        <xi:include href='../../Specs/model.global.meta.xml' />
        <xi:include href='../../Specs/model.milestoneLike.xml' />
        <xi:include href='../../Specs/model.gLike.xml' />
        <xi:include href='../../Specs/model.oddDecl.xml' />
        <xi:include href='../../Specs/model.oddRef.xml' />
        <xi:include href='../../Specs/model.phrase.xml.xml' />
        <xi:include href='../../Specs/model.specDescLike.xml' />
        <!-- inter level -->
        <xi:include href='../../Specs/model.biblLike.xml' />
        <xi:include href='../../Specs/model.headLike.xml' />
        <xi:include href='../../Specs/model.labelLike.xml' />
        <xi:include href='../../Specs/model.listLike.xml' />
        <xi:include href='../../Specs/model.noteLike.xml' />
        <xi:include href='../../Specs/model.lLike.xml' />
        <xi:include href='../../Specs/model.pLike.xml' />
        <!-- used by model.divPart -->
        <xi:include href='../../Specs/model.stageLike.xml' />
        <xi:include href='../../Specs/model.featureVal.complex.xml' />
        <xi:include href='../../Specs/model.featureVal.single.xml' />
        <xi:include href='../../Specs/model.entryPart.xml' />
        <xi:include href='../../Specs/model.entryPart.top.xml' />
        <xi:include href='../../Specs/model.eventLike.xml' />
        <xi:include href='../../Specs/model.global.edit.xml' />
        <xi:include href='../../Specs/model.global.spoken.xml' />
        <xi:include href='../../Specs/model.divPart.xml' />
        <xi:include href='../../Specs/model.persStateLike.xml' />
        <xi:include href='../../Specs/model.personLike.xml' />
        <xi:include href='../../Specs/model.personPart.xml' />
        <xi:include href='../../Specs/model.placeNamePart.xml' />
        <xi:include href='../../Specs/model.placeStateLike.xml' />
        <xi:include href='../../Specs/model.orgPart.xml' />
        <xi:include href='../../Specs/model.publicationStmtPart.agency.xml' />
        <xi:include href='../../Specs/model.publicationStmtPart.detail.xml' />
        <xi:include href='../../Specs/model.availabilityPart.xml' />
        <xi:include href='../../Specs/model.certLike.xml' />
        <xi:include href='../../Specs/model.descLike.xml' />
        <xi:include href='../../Specs/model.identEquiv.xml' />
        <xi:include href='../../Specs/model.identSynonyms.xml' />
        <xi:include href='../../Specs/model.quoteLike.xml' />
        <xi:include href='../../Specs/model.attributable.xml' />
        <xi:include href='../../Specs/model.rdgLike.xml' />
        <xi:include href='../../Specs/model.respLike.xml' />
        <xi:include href='../../Specs/model.divWrapper.xml' />
        <xi:include href='../../Specs/model.divTopPart.xml' />
        <xi:include href='../../Specs/model.divTop.xml' />
        <xi:include href='../../Specs/model.frontPart.drama.xml' />
        <xi:include href='../../Specs/model.pLike.front.xml' />
        <xi:include href='../../Specs/model.divBottomPart.xml' />
        <xi:include href='../../Specs/model.divBottom.xml' />
        <xi:include href='../../Specs/model.titlepagePart.xml' />
        <xi:include href='../../Specs/model.msQuoteLike.xml' />
        <xi:include href='../../Specs/model.msItemPart.xml' />
        <xi:include href='../../Specs/model.choicePart.xml' />
        <xi:include href='../../Specs/model.recordingPart.xml' />
        <!-- in TS-->
        <xi:include href='../../Specs/model.imprintPart.xml' />
        <xi:include href='../../Specs/model.catDescPart.xml' />
        <xi:include href='../../Specs/model.settingPart.xml' />
        <xi:include href='../../Specs/model.textDescPart.xml' />
        <xi:include href='../../Specs/model.castItemPart.xml' />
        <xi:include href='../../Specs/model.physDescPart.xml' />
        <xi:include href='../../Specs/model.addressLike.xml' />
        <xi:include href='../../Specs/model.nameLike.xml' />
        <xi:include href='../../Specs/model.persNamePart.xml' />
        <!-- from ND -->
        <xi:include href='../../Specs/model.global.xml' />
        <xi:include href='../../Specs/model.featureVal.xml' />
        <xi:include href='../../Specs/model.biblPart.xml' />
        <xi:include href='../../Specs/model.frontPart.xml' />
        <!-- These classes refer only to level 1 or to primitive lowlevel classes or to elements -->
        <xi:include href='../../Specs/model.addrPart.xml' />
        <xi:include href='../../Specs/model.pPart.data.xml' />
        <xi:include href='../../Specs/model.inter.xml' />
        <xi:include href='../../Specs/model.cmc.xml' />
        <xi:include href='../../Specs/model.common.xml' />
        <!-- needs model.inter -->
        <xi:include href='../../Specs/model.phrase.xml' />
        <!-- needs model.phrase -->
        <xi:include href='../../Specs/model.paraPart.xml' />
        <xi:include href='../../Specs/model.limitedPhrase.xml' />
        <xi:include href='../../Specs/model.divLike.xml' />
        <xi:include href='../../Specs/model.divGenLike.xml' />
        <xi:include href='../../Specs/model.div1Like.xml' />
        <xi:include href='../../Specs/model.div2Like.xml' />
        <xi:include href='../../Specs/model.div3Like.xml' />
        <xi:include href='../../Specs/model.div4Like.xml' />
        <xi:include href='../../Specs/model.div5Like.xml' />
        <xi:include href='../../Specs/model.div6Like.xml' />
        <xi:include href='../../Specs/model.div7Like.xml' />
        <!-- remainder are left overs -->
        <xi:include href='../../Specs/model.annotationLike.xml' />
        <xi:include href='../../Specs/model.annotationPart.body.xml' />
        <xi:include href='../../Specs/model.applicationLike.xml' />
        <xi:include href='../../Specs/model.teiHeaderPart.xml' />
        <xi:include href='../../Specs/model.sourceDescPart.xml' />
        <xi:include href='../../Specs/model.encodingDescPart.xml' />
        <xi:include href='../../Specs/model.editorialDeclPart.xml' />
        <xi:include href='../../Specs/model.profileDescPart.xml' />
        <xi:include href='../../Specs/model.standOffPart.xml' />
      </div>
    </div>
  </div>
  <div type='div2' xml:id='STmacros'>
    <head>Macros</head>
    <p>The infrastructure module defined by this chapter also declares a number of
        <term>macros</term>, or shortcut names for frequently occurring parts of other declarations.
      Macros are used in two ways in the TEI scheme: to stand for frequently-encountered content
      models, or parts of content models (<ptr target='#STECST' />); and to stand for attribute
      datatypes (<ptr
      target='#DTYPES'
    />).<!--Macros are implemented
as patterns in the RELAX NG schema fragments, and as parameter
entities in the XML DTD fragments.--></p>
    <div type='div3' xml:id='STECST'>
      <head>Standard Content Models</head>
      <p>As far as possible, the TEI schemas use the following set of frequently-encountered content
        models to help achieve consistency among different elements. <specList>
        <specDesc key='macro.paraContent' />
        <specDesc key='macro.limitedContent' />
        <specDesc key='macro.phraseSeq' />
        <specDesc key='macro.phraseSeq.limited' />
        <specDesc key='macro.specialPara' />
        <specDesc key='macro.xtext' />
      </specList>
      </p>
      <!-- MDH 2013-04-25: Processing instructions to insert content per 
      https://sourceforge.net/p/tei/bugs/512/. -->
      <!--    NOTE: These "insert" processing instructions are processed in P5/Utilities/expand.xsl.  -->
      <p>The present version of the TEI Guidelines includes some <?insert totalElements?> different
        elements. <ptr target='#tab-content-models' /> shows, in descending order of frequency, the
        seven most commonly used content models.<?insert tab-content-models?></p>
      <specGrp>
        <xi:include href='../../Specs/macro.abContent.xml' />
        <xi:include href='../../Specs/macro.paraContent.xml' />
        <xi:include href='../../Specs/macro.limitedContent.xml' />
        <xi:include href='../../Specs/macro.phraseSeq.xml' />
        <xi:include href='../../Specs/macro.phraseSeq.limited.xml' />
        <xi:include href='../../Specs/macro.specialPara.xml' />
        <xi:include href='../../Specs/macro.xtext.xml' />
      </specGrp>
    </div>
    <div type='div3' xml:id='DTYPES'>
      <head>Datatype Specifications</head>
      <p>The values which attributes may take in a TEI schema are defined, for the most part, by
        reference to a TEI <term>datatype specification</term>. Each such specification is defined
        in terms of other primitive datatypes, derived mostly from <ref target='#XSD2'>W3C Schema
          Datatypes</ref>, literal values, or other datatypes. This indirection makes it possible
        for a TEI application to set constraints either globally or in individual cases, by
        redefining the datatype definition or the reference to it respectively. In some cases, the
        TEI datatype includes additional usage constraints which cannot be enforced by existing
        schema languages, although a TEI-compliant processor should attempt to validate them (see
        further discussion in chapter <ptr target='#CF' />).</p>
      <p>The following element is used to define a TEI datatype: <specList>
        <specDesc key='dataSpec' />
      </specList>
      </p>
      <p>TEI-defined datatypes may be grouped into those which define normalized values for numeric
        quantities, probabilities, or temporal expressions, those which define various kinds of
        shorthand codes or keys, and those which define pointers or links.</p>
      <p>The following datatypes are used for attributes which are intended to hold normalized
        values of various kinds. First, expressions of quantity or probability: <specList>
        <specDesc key='teidata.certainty' />
        <specDesc key='teidata.probability' />
        <specDesc key='teidata.numeric' />
        <specDesc key='teidata.interval' />
        <specDesc key='teidata.count' />
      </specList>
      </p>
      <p>Examples of attributes using the <ident type='datatype'>teidata.probability</ident>
        datatype include <att>degree</att> on <gi>damage</gi> or <gi>certainty</gi>; examples of
          <ident type='datatype'>teidata.numeric</ident> include <att>quantity</att> on members of
        the <ident type='class'>att.measurement</ident> class or <att>value</att> on
          <gi>numeric</gi>; examples of <ident type='datatype'>teidata.count</ident> include
          <att>cols</att> on <gi>cell</gi> and <gi>table</gi>.</p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-1' n='Numeric Datatypes'>
        <xi:include href='../../Specs/teidata.certainty.xml' />
        <xi:include href='../../Specs/teidata.probability.xml' />
        <xi:include href='../../Specs/teidata.numeric.xml' />
        <xi:include href='../../Specs/teidata.interval.xml' />
        <xi:include href='../../Specs/teidata.count.xml' />
      </specGrp>
      <p>Next, the datatypes used for attributes which are intended to hold normalized dates or
        times, durations, truth values, and language identifiers: <specList>
        <specDesc key='teidata.duration.w3c' />
        <!-- see ND <specDesc key="teidata.duration.iso"/> -->
        <specDesc key='teidata.temporal.w3c' />
        <!-- temporary working placement -->
        <specDesc key='teidata.temporal.working' />
        <!-- see ND <specDesc key="teidata.temporal.iso"/> -->
        <specDesc key='teidata.truthValue' />
        <specDesc key='teidata.xTruthValue' />
        <specDesc key='teidata.language' />
      </specList>
      </p>
      <p>Note that in each of these cases the values used are those
      recommended by existing international standards: ISO 8601 as
      profiled by <ref target='#XSD2'>XML Schema Part 2: Datatypes
      Second Edition</ref> in the case of durations, times, and
      date; W3C Schema datatypes in the case of truth values; and BCP
      47 in the case of language<!--; and ISO 5218 in the case of
      sex-->.</p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-2' n='Normalized Datatypes'>
        <xi:include href='../../Specs/teidata.temporal.w3c.xml' />
        <xi:include href='../../Specs/teidata.temporal.working.xml' />
        <!-- included in ND <xi:include href="../../Specs/teidata.duration.iso.xml"/> -->
        <!-- included in ND <xi:include href="../../Specs/teidata.temporal.iso.xml"/> -->
        <xi:include href='../../Specs/teidata.duration.w3c.xml' />
        <xi:include href='../../Specs/teidata.truthValue.xml' />
        <xi:include href='../../Specs/teidata.xTruthValue.xml' />
        <xi:include href='../../Specs/teidata.language.xml' />
      </specGrp>
      <p>The following datatypes have more specialized uses: <specList>
        <specDesc key='teidata.namespace' />
        <specDesc key='teidata.namespaceOrName' />
        <specDesc key='teidata.outputMeasurement' />
        <specDesc key='teidata.pattern' />
        <specDesc key='teidata.point' />
        <specDesc key='teidata.pointer' />
        <specDesc key='teidata.authority' />
        <specDesc key='teidata.version' />
        <specDesc key='teidata.versionNumber' />
        <specDesc key='teidata.replacement' />
        <specDesc key='teidata.xpath' />
      </specList>
      </p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-3' n='Notation and pointer datatypes'>
        <xi:include href='../../Specs/teidata.namespace.xml' />
        <xi:include href='../../Specs/teidata.namespaceOrName.xml' />
        <xi:include href='../../Specs/teidata.outputMeasurement.xml' />
        <xi:include href='../../Specs/teidata.pattern.xml' />
        <xi:include href='../../Specs/teidata.point.xml' />
        <xi:include href='../../Specs/teidata.pointer.xml' />
        <xi:include href='../../Specs/teidata.authority.xml' />
        <xi:include href='../../Specs/teidata.version.xml' />
        <xi:include href='../../Specs/teidata.versionNumber.xml' />
        <xi:include href='../../Specs/teidata.replacement.xml' />
        <xi:include href='../../Specs/teidata.xpath.xml' />
      </specGrp>
      <p>By far the largest number of TEI attributes take values which are coded values or names of
        some kind. These values may be constrained or defined in a number of different ways, each of
        which is given a different name, as follows: <specList>
        <specDesc key='teidata.word' />
        <specDesc key='teidata.text' />
        <specDesc key='teidata.name' />
        <specDesc key='teidata.enumerated' />
        <specDesc key='teidata.gender' />
        <specDesc key='teidata.sex' />
        <specDesc key='teidata.xmlName' />
        <specDesc key='teidata.prefix' />
      </specList>
      </p>
      <p>Attributes of type <ident type='datatype'>teidata.word</ident>, such as <att>age</att> on
          <gi>person</gi>, are used to supply an identifier expressed as any kind of single token or
        word. The TEI places a few constraints on the characters which may be used for this purpose:
        only Unicode characters classified as letters, digits, punctuation characters, or symbols
        can appear in an attribute value of this kind. Note in particular that such values cannot
        include whitespace characters. Legal values include <val>cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e_content</val>, or <val>xml:id</val>, but not <val>grand
          wazoo</val>. Attributes of this kind are sometimes used to associate (by co-reference)
        elements of different types.</p>
      <p>Where identifiers are defined externally, for example as part of a database or file system,
        the inability to include whitespace or other special characters in a value may be
        problematic. In other cases, it may also be simply more convenient to supply a short
        sequence of natural language words including spaces as a single value. For these reasons, we
        also provide a datatype <ident>teidata.text</ident> which does permit whitespace and indeed
        any other Unicode character. Legal values include <val>cholmondeley</val>, <val>été</val>,
          <val>1234</val>, <val>e-content</val>, <val>xml:id</val>, and <val>grand wazoo</val>. This
        datatype should be used with care since XML will not normalize whitespace characters within
        it: for example the values <code>n="a  b"</code> (two spaces) and <code>n="a   b"</code> (three
        spaces) would be considered distinct. This case should be distinguished from that of an
        attribute permitting multiple values, each of which may be separated by whitespace which
          <emph>will</emph> be normalized (see further <ptr target='#TD-datatypes' />). </p>
      <p>Attributes of type <ident type='datatype'>teidata.name</ident> are similar to those of type
          <ident type='datatype'>teidata.word</ident>, but with the additional constraint that they
        must be legal XML identifiers, as defined by the XML 1.0 specification, or successors.
        Hence, they may not begin with digits or punctuation characters. Legal identifiers include
          <val>cholmondeley</val>, <val>été</val>, <val>e_content</val>, or <val>xml:id</val>, but
        not <val>grand wazoo</val> or <val>1234</val>. Attributes of this kind are typically used to
      represent XML element or attribute names.</p>
      <p>Attributes of type <ident type='datatype'>teidata.xmlName</ident> are similar to those of
      type <ident type='datatype'>teidata.name</ident>, but with the
      additional constraint that they must not contain a colon
      character (<mentioned>:</mentioned>, U+003A). Thus attributes of
      this kind are used to represent XML element or attribute names
      that do not have a namespace prefix.</p>
      <p>Attributes of type <ident type='datatype'>teidata.prefix</ident>, such as <att>ident</att>
      of <gi>prefixDef</gi>, are restricted to strings that form legal
      URI prefixes.<note place='bottom'>Technically <ref target='https://tools.ietf.org/html/rfc3986#section-3.1'>the
      specification</ref> permits the 26 uppercase letters
      <mentioned>A-Z</mentioned>; however, since <quote>the canonical
      form is lowercase and documents that specify schemes must do so
      with lowercase letters</quote>, the TEI <ident type='datatype'>teidata.prefix</ident> datatype does not permit
      uppercase letters.</note> Examples of valid values are
      <val>http</val>, <val>https</val>, <val>tn3270</val>,
      <val>xmlrpc.beep</val>, and <val>view-source</val>.</p>
      <p>Attributes of type <ident type='datatype'>teidata.enumerated</ident>, such as
          <att>new</att> on <gi>shift</gi> or <att>evidence</att> supplied by <ident
        type='class'
      >att.editLike</ident>, have the same definition as <ident
        type='datatype'
      >teidata.word</ident> above, with the added constraint that the word supplied is taken
        from a specific list of possibilities. In each case, the element or class specification
        which includes the definition for the attribute will also contain a list of possible values,
        together with a prose description of their intended significance. This list may be open (in
        which case the list is advisory), or closed (in which case it determines the range of legal
        values). In this latter case, the datatype will not be <ident
        type='datatype'
      >teidata.enumerated</ident>, but an explicit list of the possible values.</p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-4' n='Coded value datatypes'>
        <xi:include href='../../Specs/teidata.word.xml' />
        <xi:include href='../../Specs/teidata.text.xml' />
        <xi:include href='../../Specs/teidata.name.xml' />
        <xi:include href='../../Specs/teidata.xmlName.xml' />
        <xi:include href='../../Specs/teidata.prefix.xml' />
        <xi:include href='../../Specs/teidata.enumerated.xml' />
        <xi:include href='../../Specs/teidata.gender.xml' />
        <xi:include href='../../Specs/teidata.sex.xml' />
      </specGrp>
      <p>An attribute may, of course, take more than one value of a given type, for example a list
        of pointer values, or a list of words. In the TEI scheme, this information is regarded as a
        property of the <gi>datatype</gi> element used to document the attribute in question rather
        than as a distinct <soCalled>datatype</soCalled>, and is provided by the
          <att>minOccurs</att> or <att>maxOccurs</att> attribute. See further <ptr target='#TD-datatypes' />.</p>
      <p>In a small number of cases, an attribute may take a value of either one datatype or
        another. These cases are considered as distinct datatypes: <specList>
        <specDesc key='teidata.probCert' />
        <specDesc key='teidata.unboundedCount' />
        <specDesc key='teidata.nullOrName' />
      </specList>
      </p>
      <specGrp xmlns:rng='http://relaxng.org/ns/structure/1.0' xml:id='DTYPES-5' n='Complex datatypes'>
        <xi:include href='../../Specs/teidata.probCert.xml' />
        <xi:include href='../../Specs/teidata.unboundedCount.xml' />
        <xi:include href='../../Specs/teidata.nullOrName.xml' />
      </specGrp>
    </div>
  </div>
  <div type='div2' xml:id='STOV'>
    <head>The TEI Infrastructure Module</head>
    <p>The <ident type='module'>tei</ident> module defined by this chapter is a required component
      of any TEI schema. It provides declarations for all datatypes, and initial declarations for
      the attribute classes, model classes, and macros used by other modules in the TEI scheme. Its
      components are listed below in alphabetical order:
      <moduleSpec xml:id='DSTTEI2' ident='tei' type='core'>
      <idno type='FPI'>TEI Infrastructure</idno>
      <desc
        xml:lang='en'
        versionDate='2018-07-12'
      >Declarations for classes, datatypes, and macros available to all TEI modules</desc>
      <desc xml:lang='fr' versionDate='2018-07-09'>Infrastructure de la TEI</desc>
      <desc xml:lang='zh-TW' versionDate='2018-07-09'>所有TEI模組可用的元素集、資料類型、巨集指令之宣告</desc>
      <desc
        xml:lang='it'
        versionDate='2018-07-09'
      >Dichiarazione di classi, tipi di dati (datatype)e macro disponibili in tutti i moduli TEI</desc>
      <desc
        xml:lang='pt'
        versionDate='2018-07-09'
      >Declaraçoes de classes, tipos de dados, e macros disponíveis em todos os módulos TEI </desc>
      <desc xml:lang='ja' versionDate='2018-07-09'>全TEIモジュールで使用可能なデータ型，クラス，マクロ。</desc>
    </moduleSpec>
    </p>
    <p>The order in which declarations are made within the infrastructure module is critical, since
      several class declarations refer to others, which must therefore precede them. Other
      constraints on the order of declarations derive from the way in which the modularity of the
      TEI scheme is implemented in different schema languages. The XML DTD fragment implementing
      this TEI module makes extensive use of <term>parameter entities</term> and <term>marked
        sections</term> to effect a kind of conditional construction; the RELAX NG schema fragment
      similarly predeclares a number of patterns with null (<soCalled>notAllowed</soCalled>) values.
      These issues are further discussed in chapter <ptr target='#IM' />.</p>
  </div>
</div>

`````
