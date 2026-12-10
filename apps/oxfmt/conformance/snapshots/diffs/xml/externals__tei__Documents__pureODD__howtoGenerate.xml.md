# externals/tei/Documents/pureODD/howtoGenerate.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,551 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8" ?>
+<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml" schematypens="http://relaxng.org/ns/structure/1.0"?>
+<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml"
+	schematypens="http://purl.oclc.org/dsdl/schematron"?>
+<TEI xmlns="http://www.tei-c.org/ns/1.0">
+   <teiHeader>
+      <fileDesc>
+         <titleStmt>
+            <title>How to Make an ODD Automagically</title>
+            <author>Lou Burnard</author>
+         </titleStmt>
+         <publicationStmt>
+            <p>Unpublished draft tutorial</p>
+         </publicationStmt>
+         <sourceDesc>
+            <p>Born digital</p>
+         </sourceDesc>
+      </fileDesc>
+      <revisionDesc>
+         <change when="2017-01-03">First completish version
+         </change>
+      </revisionDesc>
+   </teiHeader>
+   <text>
+     
+      <body>
+         <p
+      >We keep telling you to make an ODD for your project. Surely there must be a way of
+            kickstarting the process automatically? Of course there is. This Guide shows you how
+            to generate an ODD automatically from a corpus of existing TEI P5 documents, and makes some
+            suggestions about how you might want to improve it.</p>
+         <div>
+            <head>Setting up the ODD by Example Stylesheet</head>
+            <p>The TEI provides a utility called <ident
+          >ODD By Example</ident> which will process a set of existing
+               TEI documents and extract from them a description of the TEI elements and classes
+               they use. This utility is an XSLT stylesheet, forming part of the standard TEI
+               Stylesheet package. You will find it in the file
+                  <ident
+          >tools/oddbyexample.xsl</ident>, within whatever folder you have used to
+               install the Stylesheet package; on a typical Linux system, this will be called
+                  <ident
+          >/usr/share/xml/tei/stylesheet</ident>. We don't describe here how to
+               install the Stylesheet package.</p>
+            <p>It is a little different from the typical XSLT stylesheet
+               in that it is designed to process a large number of separate documents rather than a
+               single one. You control its input and output by means of parameters which must be
+               passed to the XSLT processor in slightly differing ways depending on the processing
+               environment. For example, you could run the stylesheet at the command line, using a
+               command such as <ident
+          >saxon</ident> directly, or you could run it within the oXygen
+               framework, having first set up an appropriate <term
+          >transformation scenario</term>. </p>
+            <p
+        >If you are used to working at the command line, this may be the quickest and simplest
+               option. To process all the TEI files in a directory called
+                  <ident
+          >/home/me/myTEICorpus</ident> and produce a sample ODD file called
+                  <ident
+          >myGenerated.odd</ident> in the current directory, you would issue a command
+               like the following: <code
+          >saxon  -it:main -o:myGenerated.odd  /usr/share/xml/tei/stylesheet/tools/oddbyexample.xsl
+                 corpus=/home/me/myCorpus </code>
+            </p>
+            <p>(In case you are wondering, the <code
+          >-it</code> option tells saxon which template in
+               the stylesheet should be processed first.)</p>
+            <p
+        >To define an appropriate oXygen transformation scenario for the same files, you would
+               proceed as follows: <list>
+                  <item>In oXygen, open any TEI XML file in the <ident
+              >/home/me/myTEICorpus</ident>
+                     folder</item>
+                  <item>Choose <ident
+              >Transformation -> Configure Transformation Scenario(s)</ident>
+                     from the<ident> Document</ident> menu</item>
+                  <item>Click <ident
+              >New</ident> and choose "XML Transformation with XSLT"</item>
+                  <item>Give your scenario a name (<ident
+              >oddByExample</ident> for example)</item>
+                  <item>Leave <ident>XML URL</ident> as it is. Change <ident
+              >XSL URL</ident> to point to the stylesheet
+                        <ident
+              >oddbyexample.xsl</ident> in your TEI Framework directory directory.
+                     Enter <code
+              >${frameworks}/tei/xml/tei/stylesheet/tools/oddbyexample.xsl</code> to find
+                     it (yes, there <emph>are</emph> meant to be two <code
+              >tei</code>s in that path)</item>
+                  <item>Choose <ident
+              >Saxon-PE 9.4.0.4</ident> as processor</item>
+                  <item
+            >Click the little yellow wheel next to this window to select Advanced
+                     Options: you need to set <ident
+              >Template("-it")</ident> to <code>main</code>
+                  </item>
+                  <item>Click the <ident
+              >Parameters</ident> button : you need to set the
+                        <code
+              >corpus</code> parameter to contain the full name of the folder which
+                     you want to analyse. Assuming you opened one of its files in the first step
+                     above, just set the parameter to <code
+              >${cfd}</code> and click OK </item>
+                  <item>Now select the <ident>Output</ident> tab ... <list>
+                        <item>In the <ident
+                  >Save as</ident> window supply an output filename such as
+                           generated.odd </item>
+                        <item>Tick the <ident>Open in editor</ident> box </item>
+                        <item>Select the XML radio button underneath <ident
+                  >Show in results view
+                              as</ident> and click OK</item>
+                     </list>
+                  </item>
+                  <item>Launch the transformation by clicking the <ident
+              >Apply Associated</ident>
+                     button</item>
+               </list>
+              </p>
+            <p
+        >Once you have defined this transformation scenario, you can use it as often as you
+               like with any collection of files. You don't need to go through the whole of the
+               above rigmarole every time! Next time round, proceed as follows: <list
+          >
+                  <item
+            >In oXygen, open any TEI XML file in the collection you want to process </item>
+                  <item>Choose <ident
+              >Transformation -> Configure Transformation Scenario(s)</ident>
+                     from the<ident> Document</ident> menu as before </item>
+                  <item
+            >You should see the Scenario you just defined in the list of "Global"
+                     scenarios. Check the box next to it and click the <ident
+              >Apply
+                        Associated</ident> button</item>
+               </list></p><p
+        >Once this association has been made, every time you open that TEI XML file in oXygen, you can rerun
+               the transformation, just by clicking the big red triangle on the tool bar (or typing CTRL-SHIFT-T, or selecting
+               Document - Transformation - Apply Transformation Scenario)</p>
+            <p
+        >You can also edit the scenario, for example by changing the value of the parameters
+               passed on to the stylesheet, or by changing the output options. See below for a list
+               of the parameters you can modify.</p>
+         </div>
+         <div>
+            <head>Understanding the output</head>
+            <p>The ODD generated by <ident
+          >oddbyexample</ident> looks a bit strange at first. 
+               Scan the generated ODD for <gi
+          >moduleRef</gi> elements, since these are
+               particularly useful. You should see lines like the following
+               <egXML xmlns="http://www.tei-c.org/ns/Examples">
+                  <moduleRef
+              key="namesdates"
+              include="persName listPerson person"
+            />
+               </egXML>
+                This tells me that my corpus uses the elements <gi
+          >persName</gi>,
+                  <gi>listPerson</gi> and <gi
+          >person</gi> which are supplied by the TEI module
+                  <ident
+          >namesdates</ident>. No other element from that module is used in my corpus. </p>
+            <p
+        >However, my ODD also contains many lines which are less useful. For example, if one of
+               the global attributes (such as @corresp) has been used on just one of the elements in
+               your corpus, the generated ODD has to delete it explicitly from every element on
+               which it is <emph
+          >not</emph> been used. More annoyingly, perhaps, the generated ODD
+               always contains declarations of all module-specific classes whether or not elements
+               from that module have actually been used. The declarations have no effect on the
+               generated schema, but they make it harder to understand what the ODD itself is doing.</p><p
+        >
+               More usefully, the generated ODD can tell you about the values which are actually
+               used for attributes (such as <att
+          >type</att>) which are of datatype
+               teidata.enumerated.</p>
+            <p>Here's an example of the sort of thing I mean:
+               <egXML xmlns="http://www.tei-c.org/ns/Examples">
+                  <elementSpec ident="persName" mode="change">
+                     <attList>
+                        <attDef ident="corresp" mode="delete" />
+                        <attDef ident="when" mode="delete" />
+                        <attDef ident="notBefore" mode="delete" />
+                        <attDef ident="notAfter" mode="delete" />
+                        <attDef ident="key" mode="delete" />
+                        <attDef ident="type" mode="change">
+                           <valList mode="add" type="closed">
+                              <valItem ident="actor" />
+                           </valList>
+                        </attDef>
+                        <attDef ident="subtype" mode="delete" />
+                     </attList>
+                  </elementSpec></egXML>
+                This specification tells me that in my corpus the only value actually specified for
+               the attribute <att>type</att> on the element <gi
+          >persName</gi> is <val>actor</val>.
+               Other instances of this element might not specify a <att
+          >type</att> at all, of
+               course, but this is the only value actually used. It also tells me that most of the
+               other attributes made available by classes of which <gi
+          >persName</gi> is a member are
+               never actually used. For example, the attributes <att>when</att>,
+                  <att>notBefore</att> and <att
+          >notAfter</att> are all supplied by the class
+                  <ident>att.datable</ident>, of which <gi
+          >persName</gi> is a member. These
+               attributes are not used on any instance of <gi
+          >persName</gi> in my corpus. They are
+               however used on instances of at least one other member of that class (<gi
+          >date</gi>
+               in fact) and so the attribute class itself cannot be deleted from the ODD. Instead,
+               as we see here, they must be explicitly deleted from each element which does not use
+               them.</p>
+         </div>
+         <div>
+            <head>Using and improving a generated ODD</head>
+            <p
+        >What can we do with this ODD file, other than study it as a witness to the follies of
+               our encoders? We can of course process it to generate a schema and a mini-manual
+               documenting our practice, just like any other ODD. Here's a reminder of how to set up
+               an oXygen transformation scenario to do just that: <list>
+                  <item>Open your generated ODD file in oXygen</item>
+                  <item>In the <ident>Document</ident> menu, choose <ident
+              >Transformation</ident> ->
+                        <ident
+              >Configure Transformation Scenario(s)</ident>, or type CTRL-SHIFT-C,
+                     or click the spanner icon
+                     <!--(this one : <graphic url="spanner.png" height="7mm"/>)--> on the toolbar. </item>
+                  <item
+            >A list of available transformation scenarios is displayed. Tick the box next
+                     to those you want to apply: probably TEI ODD XHTML and TEI ODD to RELAXNG
+                     Compact</item>
+                  <!-- <item><graphic url="scenarios.png" height="7cm"/>
+           </item>-->
+                  <item>Click the <ident
+              >Apply Associated</ident> button to start the
+                     transformation(s); you can safely ignore the messages that scroll by in the
+                     lower window</item>
+                  <item
+            >All being well, XHTML will be displayed using your default browser, while
+                     the RELAXNG Compact output will be saved in a folder called <ident
+              >out</ident>,
+                     which oXygen will create in the current directory if necessary. </item>
+               </list></p>
+            <p
+        >You should of course check that the schema generated from this ODD does in fact
+               validate all your corpus files correctly though it would be somewhat alarming if it
+               did not. When you have some new files to add to your corpus, however, this process
+               becomes very useful, whether you decide to maintain the encoding practices already
+               established, or to expand them to cater for new usages in your new files. Maybe
+               you'll need to add new values to the permitted range for one of your attributes?
+               Maybe an attribute or element you thought you would never use needs to be restored to
+               the ODD?</p>
+            <p
+        >Suppose for example that although your ODD says that the values of <att
+          >type</att> if
+               supplied on <gi>div</gi> should be <val>chapter</val> or <val
+          >section</val>, your new
+               material includes some <gi>div</gi> elements with a <att
+          >type</att> of
+                  <val
+          >book</val>. You might decide that this is a mistake and change the data, or
+               you might decide that you need to modify the ODD. (Michael always used to say <q
+          >If
+                  there is a discrepancy between the text and the schema, in our world we trust the
+                  text</q>) Let's say you adopt the latter course. You need to locate the
+                  <gi>valList</gi> within the <gi
+          >attDef</gi> concerned, and add a new
+                  <gi>valItem</gi>. So where your ODD perhaps looks like this:
+               <egXML xmlns="http://www.tei-c.org/ns/Examples">
+                  <elementSpec ident="div" mode="change">
+                     <attList>
+                        <attDef ident="type" mode="change">
+                           <valList mode="add" type="closed">
+                              <valItem ident="chapter" />
+                              <valItem ident="section" />
+                           </valList>
+                        </attDef>
+                     </attList>
+                  </elementSpec></egXML>
+                You need to change it to read
+               <egXML xmlns="http://www.tei-c.org/ns/Examples">
+                  <elementSpec ident="div" mode="change">
+                     <attList>
+                        <attDef ident="type" mode="change">
+                           <valList mode="add" type="closed">
+                              <valItem ident="chapter" />
+                              <valItem ident="section" />
+                              <valItem ident="book" />
+                           </valList>
+                        </attDef>
+                     </attList>
+                  </elementSpec></egXML>
+            </p>
+            <p
+        >While you're there, you might like to document what you mean by each of these values,
+               for the benefit of non-English speakers, or yourself when you have forgotten whether
+                  <soCalled>section</soCalled>s contain <soCalled
+          >book</soCalled>s or vice versa.
+               You can do this by adding one or more <gi
+          >desc</gi> elements within the appropriate
+                  <gi>valItem</gi>, like this
+               <egXML xmlns="http://www.tei-c.org/ns/Examples">
+                  <elementSpec ident="div" mode="change">
+                     <attList>
+                        <attDef ident="type" mode="change">
+                           <valList mode="add" type="closed">
+                              <valItem ident="chapter"><desc
+                        xml:lang="en"
+                      >the smallest subdivisions
+                                    of a text</desc>
+                                 <desc
+                        xml:lang="fr"
+                      >les divisions les plus petites d'une
+                                    texte</desc></valItem>
+                              <valItem ident="section"><desc
+                        xml:lang="en"
+                      >a group of
+                                       <soCalled>chapter</soCalled>s within a
+                                       <soCalled>book</soCalled></desc>
+                                 <desc xml:lang="fr">un regroupement de
+                                    <soCalled>chapter</soCalled>s au sein d'un
+                                       <soCalled
+                        >book</soCalled></desc></valItem>
+                              <valItem ident="book"><desc
+                        xml:lang="en"
+                      >the largest subdivisions of
+                                    a text</desc>
+                                 <desc
+                        xml:lang="fr"
+                      >les divisions les plus grandes d'une
+                                    texte</desc></valItem>
+                           </valList>
+                        </attDef>
+                     </attList>
+                  </elementSpec></egXML>
+            </p>
+            <p
+        >Once you've made these changes, you might like to regenerate a schema from your ODD,
+               and then check that oXygen will use the new features you added. When adding a
+                  <gi
+          >div</gi> to a new document, for example, you should be offered a menu for the
+                  <att
+          >type</att> attribute including the new values and their associated help text. </p>
+            <p>Now take a look at the HTML <soCalled
+          >mini-manual</soCalled> generated from your ODD.
+               By default this will contain just an index of links pointing to detailed
+               specifications for each of the elements and classes your corpus uses. These
+               descriptions are modelled closely in appearance on the detailed specifications used
+               in the Guidelines proper. </p>
+            <p
+        >By default, the examples, descriptions, and cross references supplied for each
+               element will be just the same as those in the Guidelines. The content model and list
+               of attributes however should reflect any changes proposed by your ODD. </p>
+            <p
+        >You might like to test this by replacing one or more of the usage examples provided
+               for each element with examples taken from your own corpus.</p>
+            <p>Open your generated ODD in oXygen and locate the <gi
+          >elementSpec</gi> for the element
+               you wish to change, if there is one. (If there isn't, you will need to add one
+               yourself, of course.) For example, suppose I want to supply a better example for the
+                  <gi
+          >hi</gi> element which has been included in my ODD. A declaration has been
+               provided for this element deleting two global attributes which it does not use :
+               <egXML xmlns="http://www.tei-c.org/ns/Examples"><elementSpec
+              ident="hi"
+              mode="change"
+            >
+                     <attList>
+                        <attDef ident="facs" mode="delete" />
+                        <attDef ident="resp" mode="delete" />
+                     </attList>
+                  </elementSpec></egXML>
+                My new usage example is supplied following the <gi
+          >attList</gi>. It is encoded using
+               the <gi>exemplum</gi> element, which contains an <gi
+          >egXML</gi> element and
+               (optionally) some additional paragraphs of discussion.
+               <egXML xmlns="http://www.tei-c.org/ns/Examples"><elementSpec
+              ident="hi"
+              mode="change"
+            >
+                     <attList>
+                        <attDef ident="facs" mode="delete" />
+                        <attDef ident="resp" mode="delete" />
+                     </attList>
+                     <exemplum
+              > &lt;egXML xmlns="http://www.tei-c.org/ns/Examples"> Here's how I use
+                        it <hi>my example</hi> &lt;/egXML> </exemplum>
+                  </elementSpec></egXML>
+                Further details about the <gi
+          >exemplum</gi> element and its content are provided in
+               the appropriate section of the Guidelines, of course. Note here that when used like
+               this in a customization ODD, it replaces completely any existing <gi
+          >exemplum</gi>
+               element in the TEI source. You may like to modify your ODD like this, and regenerate
+               the HTML minimanual to check. </p>
+            <p
+        >Before doing so, however, we suggest you also add some discussion explaining what
+               your ODD is for, documenting its components and intended usage. This informal
+               documentation can be as simple or complex as you want, and you can (of course) use
+               all the range of elements provided by the TEI to express it. Add at least a
+                  <gi>div</gi> or two, with some <gi
+          >head</gi> elements, some <gi>p</gi>s and some
+                  <gi
+          >list</gi>s... You can also use some special tag documentation elements
+               provided by the <ident
+          >tagdocs</ident> module, which enable you to distinguish
+               element and attribute names in the markup, to embed formal descriptions of specific
+               elements in the prose, and many other things. Make sure that your ODD document is
+               validated against a schema which includes these specialised elements however: the
+               schema <ident>tei_odds</ident> in the <ident
+          >exemplars</ident> directory is intended
+               for this purpose. </p>
+            <p>For example, you might expand your ODD to look like this:
+               <egXML xmlns="http://www.tei-c.org/ns/Examples">
+                  <body>
+                     <div>
+                        <head
+                >A minimal TEI schema for archival transcription</head>
+                        <p
+                >This schema proposes a minimal subset of TEI elements, adequate to basic
+                           transcription of archival sources. </p>
+                        <p>Each document is transcribed as a separate <gi
+                  >text</gi> element with its
+                           own <gi
+                  >teiHeader</gi>. Subsections of the document are marked up using
+                           the <gi>div</gi> element. </p>
+                        <p
+                >The following TEI elements are used to represent these components: <specList
+                  >
+                              <specDesc key="TEI" />
+                              <specDesc key="header" />
+                              <specDesc key="text" />
+                           </specList></p>
+                        <!-- lots more prose and discussion and examples here-->
+                     </div>
+                     <div>
+                        <head>Formal Specification</head>
+                        <schemaSpec ident="minimalSchema" start="TEI">
+                           <!-- declarations from your generated ODD here -->
+                        </schemaSpec>
+                     </div>
+                  </body></egXML>
+            </p>
+            <p
+        >When an ODD like this is processed, the HTML (or other document formats) generated
+               from it by an ODD processor will contain all the text you see here. The element
+                  <gi
+          >specDesc</gi> will however be replaced by the content of the <gi
+          >desc</gi>
+               element within the specification of the element indicated by its <att
+          >key</att>
+               attribute. The <gi
+          >schemaSpec</gi> will also be processed, as you have already seen,
+               to produce formal documentation. Give it a try! </p>
+            <p
+        >There are many other things you might do once you start editing your ODD. This
+               tutorial just suggests a few that are likely to be particularly useful in the process
+               of defining a useful schema for an existing set of TEI documents. </p>
+            <p />
+         </div>
+         <div>
+            <head>Configurable parameters for the oddbyexample stylesheet</head>
+            <p>Not all of them work... see <ptr
+            target="https://github.com/TEIC/Stylesheets/issues/212"
+          /></p>
+            <table>
+               <row role="label">
+                  <cell>Parameter</cell>
+                  <cell>Function</cell>
+                  <cell>Default</cell>
+               </row>
+               <row>
+                  <cell>corpus</cell>
+                  <cell>path to directory containing input files</cell>
+                  <cell>./</cell>
+               </row>
+               <row>
+                  <cell>schema</cell>
+                  <cell>name for generated schema</cell>
+                  <cell>oddbyexample</cell>
+               </row>
+               <row>
+                  <cell>corpusList</cell>
+                  <cell>process only these input files</cell>
+                  <cell>(no constraint)</cell>
+               </row>
+               <row>
+                  <cell>prefix</cell>
+                  <cell>process only files with names starting like this</cell>
+                  <cell>(no constraint)</cell>
+               </row>
+               <row>
+                  <cell>suffix</cell>
+                  <cell>process only files with extensions like this</cell>
+                  <cell>xml</cell>
+               </row>
+               <row>
+                  <cell>defaultSource</cell>
+                  <cell>path to reference TEI declarations</cell>
+                  <cell
+            >http://www.tei-c.org/Vault/P5/current/xml/tei/odd/p5subset.xml</cell>
+               </row>
+               <row>
+                  <cell>keepGlobals</cell>
+                  <cell>whether to enumerate all global attributes</cell>
+                  <cell>false</cell>
+               </row>
+               <row>
+                  <cell>attributeList</cell>
+                  <cell
+            >specific attributes whose values should be enumerated</cell>
+                  <cell>(none)</cell>
+               </row>
+               <row>
+                  <cell>enumerateRend</cell>
+                  <cell>whether to enumerate values used for rendition</cell>
+                  <cell>false</cell>
+               </row>
+               <row>
+                  <cell>enumerateType</cell>
+                  <cell>whether to enumerate values used for type</cell>
+                  <cell>false</cell>
+               </row>
+               <row>
+                  <cell>includeHeader</cell>
+                  <cell
+            >whether to enumerate attributes of elements in TEI headers</cell>
+                  <cell>true</cell>
+               </row>
+               <row>
+                  <cell>processNonTEI</cell>
+                  <cell>whether to process non-TEI elements</cell>
+                  <cell>false</cell>
+               </row>
+               <!--     <row><cell>method</cell><cell>should generated moduleRefs use @include or @except</cell><cell>include</cell></row>
+     -->
+               <row>
+                  <cell>debug</cell>
+                  <cell>whether to print debugging information</cell>
+                  <cell>false</cell>
+               </row>
+               <row>
+                  <cell>verbose</cell>
+                  <cell>whether to produce verbose messages</cell>
+                  <cell>false</cell>
+               </row>
+            </table>
+         </div>
+      </body>
+   </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml" schematypens="http://relaxng.org/ns/structure/1.0"?>
<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml"
	schematypens="http://purl.oclc.org/dsdl/schematron"?>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
   <teiHeader>
      <fileDesc>
         <titleStmt>
            <title>How to Make an ODD Automagically</title>
            <author>Lou Burnard</author>
         </titleStmt>
         <publicationStmt>
            <p>Unpublished draft tutorial</p>
         </publicationStmt>
         <sourceDesc>
            <p>Born digital</p>
         </sourceDesc>
      </fileDesc>
      <revisionDesc>
         <change when="2017-01-03">First completish version
         </change>
      </revisionDesc>
   </teiHeader>
   <text>
     
      <body>
         <p
      >We keep telling you to make an ODD for your project. Surely there must be a way of
            kickstarting the process automatically? Of course there is. This Guide shows you how
            to generate an ODD automatically from a corpus of existing TEI P5 documents, and makes some
            suggestions about how you might want to improve it.</p>
         <div>
            <head>Setting up the ODD by Example Stylesheet</head>
            <p>The TEI provides a utility called <ident
          >ODD By Example</ident> which will process a set of existing
               TEI documents and extract from them a description of the TEI elements and classes
               they use. This utility is an XSLT stylesheet, forming part of the standard TEI
               Stylesheet package. You will find it in the file
                  <ident
          >tools/oddbyexample.xsl</ident>, within whatever folder you have used to
               install the Stylesheet package; on a typical Linux system, this will be called
                  <ident
          >/usr/share/xml/tei/stylesheet</ident>. We don't describe here how to
               install the Stylesheet package.</p>
            <p>It is a little different from the typical XSLT stylesheet
               in that it is designed to process a large number of separate documents rather than a
               single one. You control its input and output by means of parameters which must be
               passed to the XSLT processor in slightly differing ways depending on the processing
               environment. For example, you could run the stylesheet at the command line, using a
               command such as <ident
          >saxon</ident> directly, or you could run it within the oXygen
               framework, having first set up an appropriate <term
          >transformation scenario</term>. </p>
            <p
        >If you are used to working at the command line, this may be the quickest and simplest
               option. To process all the TEI files in a directory called
                  <ident
          >/home/me/myTEICorpus</ident> and produce a sample ODD file called
                  <ident
          >myGenerated.odd</ident> in the current directory, you would issue a command
               like the following: <code
          >saxon  -it:main -o:myGenerated.odd  /usr/share/xml/tei/stylesheet/tools/oddbyexample.xsl
                 corpus=/home/me/myCorpus </code>
            </p>
            <p>(In case you are wondering, the <code
          >-it</code> option tells saxon which template in
               the stylesheet should be processed first.)</p>
            <p
        >To define an appropriate oXygen transformation scenario for the same files, you would
               proceed as follows: <list>
                  <item>In oXygen, open any TEI XML file in the <ident
              >/home/me/myTEICorpus</ident>
                     folder</item>
                  <item>Choose <ident
              >Transformation -> Configure Transformation Scenario(s)</ident>
                     from the<ident> Document</ident> menu</item>
                  <item>Click <ident
              >New</ident> and choose "XML Transformation with XSLT"</item>
                  <item>Give your scenario a name (<ident
              >oddByExample</ident> for example)</item>
                  <item>Leave <ident>XML URL</ident> as it is. Change <ident
              >XSL URL</ident> to point to the stylesheet
                        <ident
              >oddbyexample.xsl</ident> in your TEI Framework directory directory.
                     Enter <code
              >${frameworks}/tei/xml/tei/stylesheet/tools/oddbyexample.xsl</code> to find
                     it (yes, there <emph>are</emph> meant to be two <code
              >tei</code>s in that path)</item>
                  <item>Choose <ident
              >Saxon-PE 9.4.0.4</ident> as processor</item>
                  <item
            >Click the little yellow wheel next to this window to select Advanced
                     Options: you need to set <ident
              >Template("-it")</ident> to <code>main</code>
                  </item>
                  <item>Click the <ident
              >Parameters</ident> button : you need to set the
                        <code
              >corpus</code> parameter to contain the full name of the folder which
                     you want to analyse. Assuming you opened one of its files in the first step
                     above, just set the parameter to <code
              >${cfd}</code> and click OK </item>
                  <item>Now select the <ident>Output</ident> tab ... <list>
                        <item>In the <ident
                  >Save as</ident> window supply an output filename such as
                           generated.odd </item>
                        <item>Tick the <ident>Open in editor</ident> box </item>
                        <item>Select the XML radio button underneath <ident
                  >Show in results view
                              as</ident> and click OK</item>
                     </list>
                  </item>
                  <item>Launch the transformation by clicking the <ident
              >Apply Associated</ident>
                     button</item>
               </list>
              </p>
            <p
        >Once you have defined this transformation scenario, you can use it as often as you
               like with any collection of files. You don't need to go through the whole of the
               above rigmarole every time! Next time round, proceed as follows: <list
          >
                  <item
            >In oXygen, open any TEI XML file in the collection you want to process </item>
                  <item>Choose <ident
              >Transformation -> Configure Transformation Scenario(s)</ident>
                     from the<ident> Document</ident> menu as before </item>
                  <item
            >You should see the Scenario you just defined in the list of "Global"
                     scenarios. Check the box next to it and click the <ident
              >Apply
                        Associated</ident> button</item>
               </list></p><p
        >Once this association has been made, every time you open that TEI XML file in oXygen, you can rerun
               the transformation, just by clicking the big red triangle on the tool bar (or typing CTRL-SHIFT-T, or selecting
               Document - Transformation - Apply Transformation Scenario)</p>
            <p
        >You can also edit the scenario, for example by changing the value of the parameters
               passed on to the stylesheet, or by changing the output options. See below for a list
               of the parameters you can modify.</p>
         </div>
         <div>
            <head>Understanding the output</head>
            <p>The ODD generated by <ident
          >oddbyexample</ident> looks a bit strange at first. 
               Scan the generated ODD for <gi
          >moduleRef</gi> elements, since these are
               particularly useful. You should see lines like the following
               <egXML xmlns="http://www.tei-c.org/ns/Examples">
                  <moduleRef
              key="namesdates"
              include="persName listPerson person"
            />
               </egXML>
                This tells me that my corpus uses the elements <gi
          >persName</gi>,
                  <gi>listPerson</gi> and <gi
          >person</gi> which are supplied by the TEI module
                  <ident
          >namesdates</ident>. No other element from that module is used in my corpus. </p>
            <p
        >However, my ODD also contains many lines which are less useful. For example, if one of
               the global attributes (such as @corresp) has been used on just one of the elements in
               your corpus, the generated ODD has to delete it explicitly from every element on
               which it is <emph
          >not</emph> been used. More annoyingly, perhaps, the generated ODD
               always contains declarations of all module-specific classes whether or not elements
               from that module have actually been used. The declarations have no effect on the
               generated schema, but they make it harder to understand what the ODD itself is doing.</p><p
        >
               More usefully, the generated ODD can tell you about the values which are actually
               used for attributes (such as <att
          >type</att>) which are of datatype
               teidata.enumerated.</p>
            <p>Here's an example of the sort of thing I mean:
               <egXML xmlns="http://www.tei-c.org/ns/Examples">
                  <elementSpec ident="persName" mode="change">
                     <attList>
                        <attDef ident="corresp" mode="delete" />
                        <attDef ident="when" mode="delete" />
                        <attDef ident="notBefore" mode="delete" />
                        <attDef ident="notAfter" mode="delete" />
                        <attDef ident="key" mode="delete" />
                        <attDef ident="type" mode="change">
                           <valList mode="add" type="closed">
                              <valItem ident="actor" />
                           </valList>
                        </attDef>
                        <attDef ident="subtype" mode="delete" />
                     </attList>
                  </elementSpec></egXML>
                This specification tells me that in my corpus the only value actually specified for
               the attribute <att>type</att> on the element <gi
          >persName</gi> is <val>actor</val>.
               Other instances of this element might not specify a <att
          >type</att> at all, of
               course, but this is the only value actually used. It also tells me that most of the
               other attributes made available by classes of which <gi
          >persName</gi> is a member are
               never actually used. For example, the attributes <att>when</att>,
                  <att>notBefore</att> and <att
          >notAfter</att> are all supplied by the class
                  <ident>att.datable</ident>, of which <gi
          >persName</gi> is a member. These
               attributes are not used on any instance of <gi
          >persName</gi> in my corpus. They are
               however used on instances of at least one other member of that class (<gi
          >date</gi>
               in fact) and so the attribute class itself cannot be deleted from the ODD. Instead,
               as we see here, they must be explicitly deleted from each element which does not use
               them.</p>
         </div>
         <div>
            <head>Using and improving a generated ODD</head>
            <p
        >What can we do with this ODD file, other than study it as a witness to the follies of
               our encoders? We can of course process it to generate a schema and a mini-manual
               documenting our practice, just like any other ODD. Here's a reminder of how to set up
               an oXygen transformation scenario to do just that: <list>
                  <item>Open your generated ODD file in oXygen</item>
                  <item>In the <ident>Document</ident> menu, choose <ident
              >Transformation</ident> ->
                        <ident
              >Configure Transformation Scenario(s)</ident>, or type CTRL-SHIFT-C,
                     or click the spanner icon
                     <!--(this one : <graphic url="spanner.png" height="7mm"/>)--> on the toolbar. </item>
                  <item
            >A list of available transformation scenarios is displayed. Tick the box next
                     to those you want to apply: probably TEI ODD XHTML and TEI ODD to RELAXNG
                     Compact</item>
                  <!-- <item><graphic url="scenarios.png" height="7cm"/>
           </item>-->
                  <item>Click the <ident
              >Apply Associated</ident> button to start the
                     transformation(s); you can safely ignore the messages that scroll by in the
                     lower window</item>
                  <item
            >All being well, XHTML will be displayed using your default browser, while
                     the RELAXNG Compact output will be saved in a folder called <ident
              >out</ident>,
                     which oXygen will create in the current directory if necessary. </item>
               </list></p>
            <p
        >You should of course check that the schema generated from this ODD does in fact
               validate all your corpus files correctly though it would be somewhat alarming if it
               did not. When you have some new files to add to your corpus, however, this process
               becomes very useful, whether you decide to maintain the encoding practices already
               established, or to expand them to cater for new usages in your new files. Maybe
               you'll need to add new values to the permitted range for one of your attributes?
               Maybe an attribute or element you thought you would never use needs to be restored to
               the ODD?</p>
            <p
        >Suppose for example that although your ODD says that the values of <att
          >type</att> if
               supplied on <gi>div</gi> should be <val>chapter</val> or <val
          >section</val>, your new
               material includes some <gi>div</gi> elements with a <att
          >type</att> of
                  <val
          >book</val>. You might decide that this is a mistake and change the data, or
               you might decide that you need to modify the ODD. (Michael always used to say <q
          >If
                  there is a discrepancy between the text and the schema, in our world we trust the
                  text</q>) Let's say you adopt the latter course. You need to locate the
                  <gi>valList</gi> within the <gi
          >attDef</gi> concerned, and add a new
                  <gi>valItem</gi>. So where your ODD perhaps looks like this:
               <egXML xmlns="http://www.tei-c.org/ns/Examples">
                  <elementSpec ident="div" mode="change">
                     <attList>
                        <attDef ident="type" mode="change">
                           <valList mode="add" type="closed">
                              <valItem ident="chapter" />
                              <valItem ident="section" />
                           </valList>
                        </attDef>
                     </attList>
                  </elementSpec></egXML>
                You need to change it to read
               <egXML xmlns="http://www.tei-c.org/ns/Examples">
                  <elementSpec ident="div" mode="change">
                     <attList>
                        <attDef ident="type" mode="change">
                           <valList mode="add" type="closed">
                              <valItem ident="chapter" />
                              <valItem ident="section" />
                              <valItem ident="book" />
                           </valList>
                        </attDef>
                     </attList>
                  </elementSpec></egXML>
            </p>
            <p
        >While you're there, you might like to document what you mean by each of these values,
               for the benefit of non-English speakers, or yourself when you have forgotten whether
                  <soCalled>section</soCalled>s contain <soCalled
          >book</soCalled>s or vice versa.
               You can do this by adding one or more <gi
          >desc</gi> elements within the appropriate
                  <gi>valItem</gi>, like this
               <egXML xmlns="http://www.tei-c.org/ns/Examples">
                  <elementSpec ident="div" mode="change">
                     <attList>
                        <attDef ident="type" mode="change">
                           <valList mode="add" type="closed">
                              <valItem ident="chapter"><desc
                        xml:lang="en"
                      >the smallest subdivisions
                                    of a text</desc>
                                 <desc
                        xml:lang="fr"
                      >les divisions les plus petites d'une
                                    texte</desc></valItem>
                              <valItem ident="section"><desc
                        xml:lang="en"
                      >a group of
                                       <soCalled>chapter</soCalled>s within a
                                       <soCalled>book</soCalled></desc>
                                 <desc xml:lang="fr">un regroupement de
                                    <soCalled>chapter</soCalled>s au sein d'un
                                       <soCalled
                        >book</soCalled></desc></valItem>
                              <valItem ident="book"><desc
                        xml:lang="en"
                      >the largest subdivisions of
                                    a text</desc>
                                 <desc
                        xml:lang="fr"
                      >les divisions les plus grandes d'une
                                    texte</desc></valItem>
                           </valList>
                        </attDef>
                     </attList>
                  </elementSpec></egXML>
            </p>
            <p
        >Once you've made these changes, you might like to regenerate a schema from your ODD,
               and then check that oXygen will use the new features you added. When adding a
                  <gi
          >div</gi> to a new document, for example, you should be offered a menu for the
                  <att
          >type</att> attribute including the new values and their associated help text. </p>
            <p>Now take a look at the HTML <soCalled
          >mini-manual</soCalled> generated from your ODD.
               By default this will contain just an index of links pointing to detailed
               specifications for each of the elements and classes your corpus uses. These
               descriptions are modelled closely in appearance on the detailed specifications used
               in the Guidelines proper. </p>
            <p
        >By default, the examples, descriptions, and cross references supplied for each
               element will be just the same as those in the Guidelines. The content model and list
               of attributes however should reflect any changes proposed by your ODD. </p>
            <p
        >You might like to test this by replacing one or more of the usage examples provided
               for each element with examples taken from your own corpus.</p>
            <p>Open your generated ODD in oXygen and locate the <gi
          >elementSpec</gi> for the element
               you wish to change, if there is one. (If there isn't, you will need to add one
               yourself, of course.) For example, suppose I want to supply a better example for the
                  <gi
          >hi</gi> element which has been included in my ODD. A declaration has been
               provided for this element deleting two global attributes which it does not use :
               <egXML xmlns="http://www.tei-c.org/ns/Examples"><elementSpec
              ident="hi"
              mode="change"
            >
                     <attList>
                        <attDef ident="facs" mode="delete" />
                        <attDef ident="resp" mode="delete" />
                     </attList>
                  </elementSpec></egXML>
                My new usage example is supplied following the <gi
          >attList</gi>. It is encoded using
               the <gi>exemplum</gi> element, which contains an <gi
          >egXML</gi> element and
               (optionally) some additional paragraphs of discussion.
               <egXML xmlns="http://www.tei-c.org/ns/Examples"><elementSpec
              ident="hi"
              mode="change"
            >
                     <attList>
                        <attDef ident="facs" mode="delete" />
                        <attDef ident="resp" mode="delete" />
                     </attList>
                     <exemplum
              > &lt;egXML xmlns="http://www.tei-c.org/ns/Examples"> Here's how I use
                        it <hi>my example</hi> &lt;/egXML> </exemplum>
                  </elementSpec></egXML>
                Further details about the <gi
          >exemplum</gi> element and its content are provided in
               the appropriate section of the Guidelines, of course. Note here that when used like
               this in a customization ODD, it replaces completely any existing <gi
          >exemplum</gi>
               element in the TEI source. You may like to modify your ODD like this, and regenerate
               the HTML minimanual to check. </p>
            <p
        >Before doing so, however, we suggest you also add some discussion explaining what
               your ODD is for, documenting its components and intended usage. This informal
               documentation can be as simple or complex as you want, and you can (of course) use
               all the range of elements provided by the TEI to express it. Add at least a
                  <gi>div</gi> or two, with some <gi
          >head</gi> elements, some <gi>p</gi>s and some
                  <gi
          >list</gi>s... You can also use some special tag documentation elements
               provided by the <ident
          >tagdocs</ident> module, which enable you to distinguish
               element and attribute names in the markup, to embed formal descriptions of specific
               elements in the prose, and many other things. Make sure that your ODD document is
               validated against a schema which includes these specialised elements however: the
               schema <ident>tei_odds</ident> in the <ident
          >exemplars</ident> directory is intended
               for this purpose. </p>
            <p>For example, you might expand your ODD to look like this:
               <egXML xmlns="http://www.tei-c.org/ns/Examples">
                  <body>
                     <div>
                        <head
                >A minimal TEI schema for archival transcription</head>
                        <p
                >This schema proposes a minimal subset of TEI elements, adequate to basic
                           transcription of archival sources. </p>
                        <p>Each document is transcribed as a separate <gi
                  >text</gi> element with its
                           own <gi
                  >teiHeader</gi>. Subsections of the document are marked up using
                           the <gi>div</gi> element. </p>
                        <p
                >The following TEI elements are used to represent these components: <specList
                  >
                              <specDesc key="TEI" />
                              <specDesc key="header" />
                              <specDesc key="text" />
                           </specList></p>
                        <!-- lots more prose and discussion and examples here-->
                     </div>
                     <div>
                        <head>Formal Specification</head>
                        <schemaSpec ident="minimalSchema" start="TEI">
                           <!-- declarations from your generated ODD here -->
                        </schemaSpec>
                     </div>
                  </body></egXML>
            </p>
            <p
        >When an ODD like this is processed, the HTML (or other document formats) generated
               from it by an ODD processor will contain all the text you see here. The element
                  <gi
          >specDesc</gi> will however be replaced by the content of the <gi
          >desc</gi>
               element within the specification of the element indicated by its <att
          >key</att>
               attribute. The <gi
          >schemaSpec</gi> will also be processed, as you have already seen,
               to produce formal documentation. Give it a try! </p>
            <p
        >There are many other things you might do once you start editing your ODD. This
               tutorial just suggests a few that are likely to be particularly useful in the process
               of defining a useful schema for an existing set of TEI documents. </p>
            <p />
         </div>
         <div>
            <head>Configurable parameters for the oddbyexample stylesheet</head>
            <p>Not all of them work... see <ptr
            target="https://github.com/TEIC/Stylesheets/issues/212"
          /></p>
            <table>
               <row role="label">
                  <cell>Parameter</cell>
                  <cell>Function</cell>
                  <cell>Default</cell>
               </row>
               <row>
                  <cell>corpus</cell>
                  <cell>path to directory containing input files</cell>
                  <cell>./</cell>
               </row>
               <row>
                  <cell>schema</cell>
                  <cell>name for generated schema</cell>
                  <cell>oddbyexample</cell>
               </row>
               <row>
                  <cell>corpusList</cell>
                  <cell>process only these input files</cell>
                  <cell>(no constraint)</cell>
               </row>
               <row>
                  <cell>prefix</cell>
                  <cell>process only files with names starting like this</cell>
                  <cell>(no constraint)</cell>
               </row>
               <row>
                  <cell>suffix</cell>
                  <cell>process only files with extensions like this</cell>
                  <cell>xml</cell>
               </row>
               <row>
                  <cell>defaultSource</cell>
                  <cell>path to reference TEI declarations</cell>
                  <cell
            >http://www.tei-c.org/Vault/P5/current/xml/tei/odd/p5subset.xml</cell>
               </row>
               <row>
                  <cell>keepGlobals</cell>
                  <cell>whether to enumerate all global attributes</cell>
                  <cell>false</cell>
               </row>
               <row>
                  <cell>attributeList</cell>
                  <cell
            >specific attributes whose values should be enumerated</cell>
                  <cell>(none)</cell>
               </row>
               <row>
                  <cell>enumerateRend</cell>
                  <cell>whether to enumerate values used for rendition</cell>
                  <cell>false</cell>
               </row>
               <row>
                  <cell>enumerateType</cell>
                  <cell>whether to enumerate values used for type</cell>
                  <cell>false</cell>
               </row>
               <row>
                  <cell>includeHeader</cell>
                  <cell
            >whether to enumerate attributes of elements in TEI headers</cell>
                  <cell>true</cell>
               </row>
               <row>
                  <cell>processNonTEI</cell>
                  <cell>whether to process non-TEI elements</cell>
                  <cell>false</cell>
               </row>
               <!--     <row><cell>method</cell><cell>should generated moduleRefs use @include or @except</cell><cell>include</cell></row>
     -->
               <row>
                  <cell>debug</cell>
                  <cell>whether to print debugging information</cell>
                  <cell>false</cell>
               </row>
               <row>
                  <cell>verbose</cell>
                  <cell>whether to produce verbose messages</cell>
                  <cell>false</cell>
               </row>
            </table>
         </div>
      </body>
   </text>
</TEI>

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
@@ -1,1 +1,784 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8"?>
+<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml" schematypens="http://relaxng.org/ns/structure/1.0"?>
+<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml"
+	schematypens="http://purl.oclc.org/dsdl/schematron"?>
+<TEI xmlns="http://www.tei-c.org/ns/1.0">
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title>How to Make an ODD Automagically</title>
+        <author>Lou Burnard</author>
+      </titleStmt>
+      <publicationStmt>
+        <p>Unpublished draft tutorial</p>
+      </publicationStmt>
+      <sourceDesc>
+        <p>Born digital</p>
+      </sourceDesc>
+    </fileDesc>
+    <revisionDesc>
+      <change when="2017-01-03">First completish version</change>
+    </revisionDesc>
+  </teiHeader>
+  <text>
+    <body>
+      <p>
+        We keep telling you to make an ODD for your project. Surely there must be a way of
+            kickstarting the process automatically? Of course there is. This Guide shows you how
+            to generate an ODD automatically from a corpus of existing TEI P5 documents, and makes
+        some
+            suggestions about how you might want to improve it.
+      </p>
+      <div>
+        <head>Setting up the ODD by Example Stylesheet</head>
+        <p>
+          The TEI provides a utility called
+          <ident>ODD By Example</ident>
+          which will process a set of existing
+               TEI documents and extract from them a description of the TEI elements and classes
+               they use. This utility is an XSLT stylesheet, forming part of the standard TEI
+               Stylesheet package. You will find it in the file
+          <ident>tools/oddbyexample.xsl</ident>
+          , within whatever folder you have used to
+               install the Stylesheet package; on a typical Linux system, this will be called
+          <ident>/usr/share/xml/tei/stylesheet</ident>
+          . We don't describe here how to
+               install the Stylesheet package.
+        </p>
+        <p>
+          It is a little different from the typical XSLT stylesheet
+               in that it is designed to process a large number of separate documents rather than a
+               single one. You control its input and output by means of parameters which must be
+               passed to the XSLT processor in slightly differing ways depending on the processing
+               environment. For example, you could run the stylesheet at the command line, using a
+               command such as
+          <ident>saxon</ident>
+          directly, or you could run it within the oXygen
+               framework, having first set up an appropriate
+          <term>transformation scenario</term>
+          .
+        </p>
+        <p>
+          If you are used to working at the command line, this may be the quickest and simplest
+               option. To process all the TEI files in a directory called
+          <ident>/home/me/myTEICorpus</ident>
+          and produce a sample ODD file called
+          <ident>myGenerated.odd</ident>
+          in the current directory, you would issue a command
+               like the following:
+          <code>
+            saxon  -it:main -o:myGenerated.odd  /usr/share/xml/tei/stylesheet/tools/oddbyexample.xsl
+                 corpus=/home/me/myCorpus
+          </code>
+        </p>
+        <p>
+          (In case you are wondering, the
+          <code>-it</code>
+          option tells saxon which template in
+               the stylesheet should be processed first.)
+        </p>
+        <p>
+          To define an appropriate oXygen transformation scenario for the same files, you would
+               proceed as follows:
+          <list>
+            <item>
+              In oXygen, open any TEI XML file in the
+              <ident>/home/me/myTEICorpus</ident>
+              folder
+            </item>
+            <item>
+              Choose
+              <ident>Transformation -> Configure Transformation Scenario(s)</ident>
+              from the
+              <ident>Document</ident>
+              menu
+            </item>
+            <item>
+              Click
+              <ident>New</ident>
+              and choose "XML Transformation with XSLT"
+            </item>
+            <item>
+              Give your scenario a name (
+              <ident>oddByExample</ident>
+              for example)
+            </item>
+            <item>
+              Leave
+              <ident>XML URL</ident>
+              as it is. Change
+              <ident>XSL URL</ident>
+              to point to the stylesheet
+              <ident>oddbyexample.xsl</ident>
+              in your TEI Framework directory directory.
+                     Enter
+              <code>${frameworks}/tei/xml/tei/stylesheet/tools/oddbyexample.xsl</code>
+              to find
+                     it (yes, there
+              <emph>are</emph>
+              meant to be two
+              <code>tei</code>
+              s in that path)
+            </item>
+            <item>
+              Choose
+              <ident>Saxon-PE 9.4.0.4</ident>
+              as processor
+            </item>
+            <item>
+              Click the little yellow wheel next to this window to select Advanced
+                     Options: you need to set
+              <ident>Template("-it")</ident>
+              to
+              <code>main</code>
+            </item>
+            <item>
+              Click the
+              <ident>Parameters</ident>
+              button : you need to set the
+              <code>corpus</code>
+              parameter to contain the full name of the folder which
+                     you want to analyse. Assuming you opened one of its files in the first step
+                     above, just set the parameter to
+              <code>${cfd}</code>
+              and click OK
+            </item>
+            <item>
+              Now select the
+              <ident>Output</ident>
+              tab ...
+              <list>
+                <item>
+                  In the
+                  <ident>Save as</ident>
+                  window supply an output filename such as
+                           generated.odd
+                </item>
+                <item>
+                  Tick the
+                  <ident>Open in editor</ident>
+                  box
+                </item>
+                <item>
+                  Select the XML radio button underneath
+                  <ident>
+                    Show in results view
+                              as
+                  </ident>
+                  and click OK
+                </item>
+              </list>
+            </item>
+            <item>
+              Launch the transformation by clicking the
+              <ident>Apply Associated</ident>
+              button
+            </item>
+          </list>
+        </p>
+        <p>
+          Once you have defined this transformation scenario, you can use it as often as you
+               like with any collection of files. You don't need to go through the whole of the
+               above rigmarole every time! Next time round, proceed as follows:
+          <list>
+            <item>In oXygen, open any TEI XML file in the collection you want to process</item>
+            <item>
+              Choose
+              <ident>Transformation -> Configure Transformation Scenario(s)</ident>
+              from the
+              <ident>Document</ident>
+              menu as before
+            </item>
+            <item>
+              You should see the Scenario you just defined in the list of "Global"
+                     scenarios. Check the box next to it and click the
+              <ident>
+                Apply
+                        Associated
+              </ident>
+              button
+            </item>
+          </list>
+        </p>
+        <p>
+          Once this association has been made, every time you open that TEI XML file in oXygen, you
+          can rerun
+               the transformation, just by clicking the big red triangle on the tool bar (or typing
+          CTRL-SHIFT-T, or selecting
+               Document - Transformation - Apply Transformation Scenario)
+        </p>
+        <p>
+          You can also edit the scenario, for example by changing the value of the parameters
+               passed on to the stylesheet, or by changing the output options. See below for a list
+               of the parameters you can modify.
+        </p>
+      </div>
+      <div>
+        <head>Understanding the output</head>
+        <p>
+          The ODD generated by
+          <ident>oddbyexample</ident>
+          looks a bit strange at first. 
+               Scan the generated ODD for
+          <gi>moduleRef</gi>
+          elements, since these are
+               particularly useful. You should see lines like the following
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <moduleRef
+              include="persName listPerson person"
+              key="namesdates"/>
+          </egXML>
+          This tells me that my corpus uses the elements
+          <gi>persName</gi>
+          ,
+          <gi>listPerson</gi>
+          and
+          <gi>person</gi>
+          which are supplied by the TEI module
+          <ident>namesdates</ident>
+          . No other element from that module is used in my corpus.
+        </p>
+        <p>
+          However, my ODD also contains many lines which are less useful. For example, if one of
+               the global attributes (such as @corresp) has been used on just one of the elements in
+               your corpus, the generated ODD has to delete it explicitly from every element on
+               which it is
+          <emph>not</emph>
+          been used. More annoyingly, perhaps, the generated ODD
+               always contains declarations of all module-specific classes whether or not elements
+               from that module have actually been used. The declarations have no effect on the
+               generated schema, but they make it harder to understand what the ODD itself is doing.
+        </p>
+        <p>
+          More usefully, the generated ODD can tell you about the values which are actually
+               used for attributes (such as
+          <att>type</att>
+          ) which are of datatype
+               teidata.enumerated.
+        </p>
+        <p>
+          Here's an example of the sort of thing I mean:
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <elementSpec
+              ident="persName"
+              mode="change">
+              <attList>
+                <attDef
+                  ident="corresp"
+                  mode="delete"/>
+                <attDef
+                  ident="when"
+                  mode="delete"/>
+                <attDef
+                  ident="notBefore"
+                  mode="delete"/>
+                <attDef
+                  ident="notAfter"
+                  mode="delete"/>
+                <attDef
+                  ident="key"
+                  mode="delete"/>
+                <attDef
+                  ident="type"
+                  mode="change">
+                  <valList
+                    mode="add"
+                    type="closed">
+                    <valItem ident="actor"/>
+                  </valList>
+                </attDef>
+                <attDef
+                  ident="subtype"
+                  mode="delete"/>
+              </attList>
+            </elementSpec>
+          </egXML>
+          This specification tells me that in my corpus the only value actually specified for
+               the attribute
+          <att>type</att>
+          on the element
+          <gi>persName</gi>
+          is
+          <val>actor</val>
+          .
+               Other instances of this element might not specify a
+          <att>type</att>
+          at all, of
+               course, but this is the only value actually used. It also tells me that most of the
+               other attributes made available by classes of which
+          <gi>persName</gi>
+          is a member are
+               never actually used. For example, the attributes
+          <att>when</att>
+          ,
+          <att>notBefore</att>
+          and
+          <att>notAfter</att>
+          are all supplied by the class
+          <ident>att.datable</ident>
+          , of which
+          <gi>persName</gi>
+          is a member. These
+               attributes are not used on any instance of
+          <gi>persName</gi>
+          in my corpus. They are
+               however used on instances of at least one other member of that class (
+          <gi>date</gi>
+          in fact) and so the attribute class itself cannot be deleted from the ODD. Instead,
+               as we see here, they must be explicitly deleted from each element which does not use
+               them.
+        </p>
+      </div>
+      <div>
+        <head>Using and improving a generated ODD</head>
+        <p>
+          What can we do with this ODD file, other than study it as a witness to the follies of
+               our encoders? We can of course process it to generate a schema and a mini-manual
+               documenting our practice, just like any other ODD. Here's a reminder of how to set up
+               an oXygen transformation scenario to do just that:
+          <list>
+            <item>Open your generated ODD file in oXygen</item>
+            <item>
+              In the
+              <ident>Document</ident>
+              menu, choose
+              <ident>Transformation</ident>
+              ->
+              <ident>Configure Transformation Scenario(s)</ident>
+              , or type CTRL-SHIFT-C,
+                     or click the spanner icon
+              <!--(this one : <graphic url="spanner.png" height="7mm"/>)-->
+              on the toolbar.
+            </item>
+            <item>
+              A list of available transformation scenarios is displayed. Tick the box next
+                     to those you want to apply: probably TEI ODD XHTML and TEI ODD to RELAXNG
+                     Compact
+            </item>
+            <!-- <item><graphic url="scenarios.png" height="7cm"/>
+           </item>-->
+            <item>
+              Click the
+              <ident>Apply Associated</ident>
+              button to start the
+                     transformation(s); you can safely ignore the messages that scroll by in the
+                     lower window
+            </item>
+            <item>
+              All being well, XHTML will be displayed using your default browser, while
+                     the RELAXNG Compact output will be saved in a folder called
+              <ident>out</ident>
+              ,
+                     which oXygen will create in the current directory if necessary.
+            </item>
+          </list>
+        </p>
+        <p>
+          You should of course check that the schema generated from this ODD does in fact
+               validate all your corpus files correctly though it would be somewhat alarming if it
+               did not. When you have some new files to add to your corpus, however, this process
+               becomes very useful, whether you decide to maintain the encoding practices already
+               established, or to expand them to cater for new usages in your new files. Maybe
+               you'll need to add new values to the permitted range for one of your attributes?
+               Maybe an attribute or element you thought you would never use needs to be restored to
+               the ODD?
+        </p>
+        <p>
+          Suppose for example that although your ODD says that the values of
+          <att>type</att>
+          if
+               supplied on
+          <gi>div</gi>
+          should be
+          <val>chapter</val>
+          or
+          <val>section</val>
+          , your new
+               material includes some
+          <gi>div</gi>
+          elements with a
+          <att>type</att>
+          of
+          <val>book</val>
+          . You might decide that this is a mistake and change the data, or
+               you might decide that you need to modify the ODD. (Michael always used to say
+          <q>
+            If
+                  there is a discrepancy between the text and the schema, in our world we trust the
+                  text
+          </q>
+          ) Let's say you adopt the latter course. You need to locate the
+          <gi>valList</gi>
+          within the
+          <gi>attDef</gi>
+          concerned, and add a new
+          <gi>valItem</gi>
+          . So where your ODD perhaps looks like this:
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <elementSpec
+              ident="div"
+              mode="change">
+              <attList>
+                <attDef
+                  ident="type"
+                  mode="change">
+                  <valList
+                    mode="add"
+                    type="closed">
+                    <valItem ident="chapter"/>
+                    <valItem ident="section"/>
+                  </valList>
+                </attDef>
+              </attList>
+            </elementSpec>
+          </egXML>
+          You need to change it to read
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <elementSpec
+              ident="div"
+              mode="change">
+              <attList>
+                <attDef
+                  ident="type"
+                  mode="change">
+                  <valList
+                    mode="add"
+                    type="closed">
+                    <valItem ident="chapter"/>
+                    <valItem ident="section"/>
+                    <valItem ident="book"/>
+                  </valList>
+                </attDef>
+              </attList>
+            </elementSpec>
+          </egXML>
+        </p>
+        <p>
+          While you're there, you might like to document what you mean by each of these values,
+               for the benefit of non-English speakers, or yourself when you have forgotten whether
+          <soCalled>section</soCalled>
+          s contain
+          <soCalled>book</soCalled>
+          s or vice versa.
+               You can do this by adding one or more
+          <gi>desc</gi>
+          elements within the appropriate
+          <gi>valItem</gi>
+          , like this
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <elementSpec
+              ident="div"
+              mode="change">
+              <attList>
+                <attDef
+                  ident="type"
+                  mode="change">
+                  <valList
+                    mode="add"
+                    type="closed">
+                    <valItem ident="chapter">
+                      <desc xml:lang="en">
+                        the smallest subdivisions
+                                    of a text
+                      </desc>
+                      <desc xml:lang="fr">
+                        les divisions les plus petites d'une
+                                    texte
+                      </desc>
+                    </valItem>
+                    <valItem ident="section">
+                      <desc xml:lang="en">
+                        a group of
+                        <soCalled>chapter</soCalled>
+                        s within a
+                        <soCalled>book</soCalled>
+                      </desc>
+                      <desc xml:lang="fr">
+                        un regroupement de
+                        <soCalled>chapter</soCalled>
+                        s au sein d'un
+                        <soCalled>book</soCalled>
+                      </desc>
+                    </valItem>
+                    <valItem ident="book">
+                      <desc xml:lang="en">
+                        the largest subdivisions of
+                                    a text
+                      </desc>
+                      <desc xml:lang="fr">
+                        les divisions les plus grandes d'une
+                                    texte
+                      </desc>
+                    </valItem>
+                  </valList>
+                </attDef>
+              </attList>
+            </elementSpec>
+          </egXML>
+        </p>
+        <p>
+          Once you've made these changes, you might like to regenerate a schema from your ODD,
+               and then check that oXygen will use the new features you added. When adding a
+          <gi>div</gi>
+          to a new document, for example, you should be offered a menu for the
+          <att>type</att>
+          attribute including the new values and their associated help text.
+        </p>
+        <p>
+          Now take a look at the HTML
+          <soCalled>mini-manual</soCalled>
+          generated from your ODD.
+               By default this will contain just an index of links pointing to detailed
+               specifications for each of the elements and classes your corpus uses. These
+               descriptions are modelled closely in appearance on the detailed specifications used
+               in the Guidelines proper.
+        </p>
+        <p>
+          By default, the examples, descriptions, and cross references supplied for each
+               element will be just the same as those in the Guidelines. The content model and list
+               of attributes however should reflect any changes proposed by your ODD.
+        </p>
+        <p>
+          You might like to test this by replacing one or more of the usage examples provided
+               for each element with examples taken from your own corpus.
+        </p>
+        <p>
+          Open your generated ODD in oXygen and locate the
+          <gi>elementSpec</gi>
+          for the element
+               you wish to change, if there is one. (If there isn't, you will need to add one
+               yourself, of course.) For example, suppose I want to supply a better example for the
+          <gi>hi</gi>
+          element which has been included in my ODD. A declaration has been
+               provided for this element deleting two global attributes which it does not use :
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <elementSpec
+              ident="hi"
+              mode="change">
+              <attList>
+                <attDef
+                  ident="facs"
+                  mode="delete"/>
+                <attDef
+                  ident="resp"
+                  mode="delete"/>
+              </attList>
+            </elementSpec>
+          </egXML>
+          My new usage example is supplied following the
+          <gi>attList</gi>
+          . It is encoded using
+               the
+          <gi>exemplum</gi>
+          element, which contains an
+          <gi>egXML</gi>
+          element and
+               (optionally) some additional paragraphs of discussion.
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <elementSpec
+              ident="hi"
+              mode="change">
+              <attList>
+                <attDef
+                  ident="facs"
+                  mode="delete"/>
+                <attDef
+                  ident="resp"
+                  mode="delete"/>
+              </attList>
+              <exemplum>
+                &lt;
+                egXML xmlns="http://www.tei-c.org/ns/Examples"> Here's how I use
+                        it
+                <hi>my example</hi>
+                &lt;
+                /egXML>
+              </exemplum>
+            </elementSpec>
+          </egXML>
+          Further details about the
+          <gi>exemplum</gi>
+          element and its content are provided in
+               the appropriate section of the Guidelines, of course. Note here that when used like
+               this in a customization ODD, it replaces completely any existing
+          <gi>exemplum</gi>
+          element in the TEI source. You may like to modify your ODD like this, and regenerate
+               the HTML minimanual to check.
+        </p>
+        <p>
+          Before doing so, however, we suggest you also add some discussion explaining what
+               your ODD is for, documenting its components and intended usage. This informal
+               documentation can be as simple or complex as you want, and you can (of course) use
+               all the range of elements provided by the TEI to express it. Add at least a
+          <gi>div</gi>
+          or two, with some
+          <gi>head</gi>
+          elements, some
+          <gi>p</gi>
+          s and some
+          <gi>list</gi>
+          s... You can also use some special tag documentation elements
+               provided by the
+          <ident>tagdocs</ident>
+          module, which enable you to distinguish
+               element and attribute names in the markup, to embed formal descriptions of specific
+               elements in the prose, and many other things. Make sure that your ODD document is
+               validated against a schema which includes these specialised elements however: the
+               schema
+          <ident>tei_odds</ident>
+          in the
+          <ident>exemplars</ident>
+          directory is intended
+               for this purpose.
+        </p>
+        <p>
+          For example, you might expand your ODD to look like this:
+          <egXML xmlns="http://www.tei-c.org/ns/Examples">
+            <body>
+              <div>
+                <head>A minimal TEI schema for archival transcription</head>
+                <p>
+                  This schema proposes a minimal subset of TEI elements, adequate to basic
+                           transcription of archival sources.
+                </p>
+                <p>
+                  Each document is transcribed as a separate
+                  <gi>text</gi>
+                  element with its
+                           own
+                  <gi>teiHeader</gi>
+                  . Subsections of the document are marked up using
+                           the
+                  <gi>div</gi>
+                  element.
+                </p>
+                <p>
+                  The following TEI elements are used to represent these components:
+                  <specList>
+                    <specDesc key="TEI"/>
+                    <specDesc key="header"/>
+                    <specDesc key="text"/>
+                  </specList>
+                </p>
+                <!-- lots more prose and discussion and examples here-->
+              </div>
+              <div>
+                <head>Formal Specification</head>
+                <schemaSpec
+                  ident="minimalSchema"
+                  start="TEI">
+                  <!-- declarations from your generated ODD here -->
+                </schemaSpec>
+              </div>
+            </body>
+          </egXML>
+        </p>
+        <p>
+          When an ODD like this is processed, the HTML (or other document formats) generated
+               from it by an ODD processor will contain all the text you see here. The element
+          <gi>specDesc</gi>
+          will however be replaced by the content of the
+          <gi>desc</gi>
+          element within the specification of the element indicated by its
+          <att>key</att>
+          attribute. The
+          <gi>schemaSpec</gi>
+          will also be processed, as you have already seen,
+               to produce formal documentation. Give it a try!
+        </p>
+        <p>
+          There are many other things you might do once you start editing your ODD. This
+               tutorial just suggests a few that are likely to be particularly useful in the process
+               of defining a useful schema for an existing set of TEI documents.
+        </p>
+        <p/>
+      </div>
+      <div>
+        <head>Configurable parameters for the oddbyexample stylesheet</head>
+        <p>
+          Not all of them work... see
+          <ptr target="https://github.com/TEIC/Stylesheets/issues/212"/>
+        </p>
+        <table>
+          <row role="label">
+            <cell>Parameter</cell>
+            <cell>Function</cell>
+            <cell>Default</cell>
+          </row>
+          <row>
+            <cell>corpus</cell>
+            <cell>path to directory containing input files</cell>
+            <cell>./</cell>
+          </row>
+          <row>
+            <cell>schema</cell>
+            <cell>name for generated schema</cell>
+            <cell>oddbyexample</cell>
+          </row>
+          <row>
+            <cell>corpusList</cell>
+            <cell>process only these input files</cell>
+            <cell>(no constraint)</cell>
+          </row>
+          <row>
+            <cell>prefix</cell>
+            <cell>process only files with names starting like this</cell>
+            <cell>(no constraint)</cell>
+          </row>
+          <row>
+            <cell>suffix</cell>
+            <cell>process only files with extensions like this</cell>
+            <cell>xml</cell>
+          </row>
+          <row>
+            <cell>defaultSource</cell>
+            <cell>path to reference TEI declarations</cell>
+            <cell>http://www.tei-c.org/Vault/P5/current/xml/tei/odd/p5subset.xml</cell>
+          </row>
+          <row>
+            <cell>keepGlobals</cell>
+            <cell>whether to enumerate all global attributes</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>attributeList</cell>
+            <cell>specific attributes whose values should be enumerated</cell>
+            <cell>(none)</cell>
+          </row>
+          <row>
+            <cell>enumerateRend</cell>
+            <cell>whether to enumerate values used for rendition</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>enumerateType</cell>
+            <cell>whether to enumerate values used for type</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>includeHeader</cell>
+            <cell>whether to enumerate attributes of elements in TEI headers</cell>
+            <cell>true</cell>
+          </row>
+          <row>
+            <cell>processNonTEI</cell>
+            <cell>whether to process non-TEI elements</cell>
+            <cell>false</cell>
+          </row>
+          <!--     <row><cell>method</cell><cell>should generated moduleRefs use @include or @except</cell><cell>include</cell></row>
+     -->
+          <row>
+            <cell>debug</cell>
+            <cell>whether to print debugging information</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>verbose</cell>
+            <cell>whether to produce verbose messages</cell>
+            <cell>false</cell>
+          </row>
+        </table>
+      </div>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml" schematypens="http://relaxng.org/ns/structure/1.0"?>
<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml"
	schematypens="http://purl.oclc.org/dsdl/schematron"?>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>How to Make an ODD Automagically</title>
        <author>Lou Burnard</author>
      </titleStmt>
      <publicationStmt>
        <p>Unpublished draft tutorial</p>
      </publicationStmt>
      <sourceDesc>
        <p>Born digital</p>
      </sourceDesc>
    </fileDesc>
    <revisionDesc>
      <change when="2017-01-03">First completish version</change>
    </revisionDesc>
  </teiHeader>
  <text>
    <body>
      <p>
        We keep telling you to make an ODD for your project. Surely there must be a way of
            kickstarting the process automatically? Of course there is. This Guide shows you how
            to generate an ODD automatically from a corpus of existing TEI P5 documents, and makes
        some
            suggestions about how you might want to improve it.
      </p>
      <div>
        <head>Setting up the ODD by Example Stylesheet</head>
        <p>
          The TEI provides a utility called
          <ident>ODD By Example</ident>
          which will process a set of existing
               TEI documents and extract from them a description of the TEI elements and classes
               they use. This utility is an XSLT stylesheet, forming part of the standard TEI
               Stylesheet package. You will find it in the file
          <ident>tools/oddbyexample.xsl</ident>
          , within whatever folder you have used to
               install the Stylesheet package; on a typical Linux system, this will be called
          <ident>/usr/share/xml/tei/stylesheet</ident>
          . We don't describe here how to
               install the Stylesheet package.
        </p>
        <p>
          It is a little different from the typical XSLT stylesheet
               in that it is designed to process a large number of separate documents rather than a
               single one. You control its input and output by means of parameters which must be
               passed to the XSLT processor in slightly differing ways depending on the processing
               environment. For example, you could run the stylesheet at the command line, using a
               command such as
          <ident>saxon</ident>
          directly, or you could run it within the oXygen
               framework, having first set up an appropriate
          <term>transformation scenario</term>
          .
        </p>
        <p>
          If you are used to working at the command line, this may be the quickest and simplest
               option. To process all the TEI files in a directory called
          <ident>/home/me/myTEICorpus</ident>
          and produce a sample ODD file called
          <ident>myGenerated.odd</ident>
          in the current directory, you would issue a command
               like the following:
          <code>
            saxon  -it:main -o:myGenerated.odd  /usr/share/xml/tei/stylesheet/tools/oddbyexample.xsl
                 corpus=/home/me/myCorpus
          </code>
        </p>
        <p>
          (In case you are wondering, the
          <code>-it</code>
          option tells saxon which template in
               the stylesheet should be processed first.)
        </p>
        <p>
          To define an appropriate oXygen transformation scenario for the same files, you would
               proceed as follows:
          <list>
            <item>
              In oXygen, open any TEI XML file in the
              <ident>/home/me/myTEICorpus</ident>
              folder
            </item>
            <item>
              Choose
              <ident>Transformation -> Configure Transformation Scenario(s)</ident>
              from the
              <ident>Document</ident>
              menu
            </item>
            <item>
              Click
              <ident>New</ident>
              and choose "XML Transformation with XSLT"
            </item>
            <item>
              Give your scenario a name (
              <ident>oddByExample</ident>
              for example)
            </item>
            <item>
              Leave
              <ident>XML URL</ident>
              as it is. Change
              <ident>XSL URL</ident>
              to point to the stylesheet
              <ident>oddbyexample.xsl</ident>
              in your TEI Framework directory directory.
                     Enter
              <code>${frameworks}/tei/xml/tei/stylesheet/tools/oddbyexample.xsl</code>
              to find
                     it (yes, there
              <emph>are</emph>
              meant to be two
              <code>tei</code>
              s in that path)
            </item>
            <item>
              Choose
              <ident>Saxon-PE 9.4.0.4</ident>
              as processor
            </item>
            <item>
              Click the little yellow wheel next to this window to select Advanced
                     Options: you need to set
              <ident>Template("-it")</ident>
              to
              <code>main</code>
            </item>
            <item>
              Click the
              <ident>Parameters</ident>
              button : you need to set the
              <code>corpus</code>
              parameter to contain the full name of the folder which
                     you want to analyse. Assuming you opened one of its files in the first step
                     above, just set the parameter to
              <code>${cfd}</code>
              and click OK
            </item>
            <item>
              Now select the
              <ident>Output</ident>
              tab ...
              <list>
                <item>
                  In the
                  <ident>Save as</ident>
                  window supply an output filename such as
                           generated.odd
                </item>
                <item>
                  Tick the
                  <ident>Open in editor</ident>
                  box
                </item>
                <item>
                  Select the XML radio button underneath
                  <ident>
                    Show in results view
                              as
                  </ident>
                  and click OK
                </item>
              </list>
            </item>
            <item>
              Launch the transformation by clicking the
              <ident>Apply Associated</ident>
              button
            </item>
          </list>
        </p>
        <p>
          Once you have defined this transformation scenario, you can use it as often as you
               like with any collection of files. You don't need to go through the whole of the
               above rigmarole every time! Next time round, proceed as follows:
          <list>
            <item>In oXygen, open any TEI XML file in the collection you want to process</item>
            <item>
              Choose
              <ident>Transformation -> Configure Transformation Scenario(s)</ident>
              from the
              <ident>Document</ident>
              menu as before
            </item>
            <item>
              You should see the Scenario you just defined in the list of "Global"
                     scenarios. Check the box next to it and click the
              <ident>
                Apply
                        Associated
              </ident>
              button
            </item>
          </list>
        </p>
        <p>
          Once this association has been made, every time you open that TEI XML file in oXygen, you
          can rerun
               the transformation, just by clicking the big red triangle on the tool bar (or typing
          CTRL-SHIFT-T, or selecting
               Document - Transformation - Apply Transformation Scenario)
        </p>
        <p>
          You can also edit the scenario, for example by changing the value of the parameters
               passed on to the stylesheet, or by changing the output options. See below for a list
               of the parameters you can modify.
        </p>
      </div>
      <div>
        <head>Understanding the output</head>
        <p>
          The ODD generated by
          <ident>oddbyexample</ident>
          looks a bit strange at first. 
               Scan the generated ODD for
          <gi>moduleRef</gi>
          elements, since these are
               particularly useful. You should see lines like the following
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <moduleRef
              include="persName listPerson person"
              key="namesdates"/>
          </egXML>
          This tells me that my corpus uses the elements
          <gi>persName</gi>
          ,
          <gi>listPerson</gi>
          and
          <gi>person</gi>
          which are supplied by the TEI module
          <ident>namesdates</ident>
          . No other element from that module is used in my corpus.
        </p>
        <p>
          However, my ODD also contains many lines which are less useful. For example, if one of
               the global attributes (such as @corresp) has been used on just one of the elements in
               your corpus, the generated ODD has to delete it explicitly from every element on
               which it is
          <emph>not</emph>
          been used. More annoyingly, perhaps, the generated ODD
               always contains declarations of all module-specific classes whether or not elements
               from that module have actually been used. The declarations have no effect on the
               generated schema, but they make it harder to understand what the ODD itself is doing.
        </p>
        <p>
          More usefully, the generated ODD can tell you about the values which are actually
               used for attributes (such as
          <att>type</att>
          ) which are of datatype
               teidata.enumerated.
        </p>
        <p>
          Here's an example of the sort of thing I mean:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec
              ident="persName"
              mode="change">
              <attList>
                <attDef
                  ident="corresp"
                  mode="delete"/>
                <attDef
                  ident="when"
                  mode="delete"/>
                <attDef
                  ident="notBefore"
                  mode="delete"/>
                <attDef
                  ident="notAfter"
                  mode="delete"/>
                <attDef
                  ident="key"
                  mode="delete"/>
                <attDef
                  ident="type"
                  mode="change">
                  <valList
                    mode="add"
                    type="closed">
                    <valItem ident="actor"/>
                  </valList>
                </attDef>
                <attDef
                  ident="subtype"
                  mode="delete"/>
              </attList>
            </elementSpec>
          </egXML>
          This specification tells me that in my corpus the only value actually specified for
               the attribute
          <att>type</att>
          on the element
          <gi>persName</gi>
          is
          <val>actor</val>
          .
               Other instances of this element might not specify a
          <att>type</att>
          at all, of
               course, but this is the only value actually used. It also tells me that most of the
               other attributes made available by classes of which
          <gi>persName</gi>
          is a member are
               never actually used. For example, the attributes
          <att>when</att>
          ,
          <att>notBefore</att>
          and
          <att>notAfter</att>
          are all supplied by the class
          <ident>att.datable</ident>
          , of which
          <gi>persName</gi>
          is a member. These
               attributes are not used on any instance of
          <gi>persName</gi>
          in my corpus. They are
               however used on instances of at least one other member of that class (
          <gi>date</gi>
          in fact) and so the attribute class itself cannot be deleted from the ODD. Instead,
               as we see here, they must be explicitly deleted from each element which does not use
               them.
        </p>
      </div>
      <div>
        <head>Using and improving a generated ODD</head>
        <p>
          What can we do with this ODD file, other than study it as a witness to the follies of
               our encoders? We can of course process it to generate a schema and a mini-manual
               documenting our practice, just like any other ODD. Here's a reminder of how to set up
               an oXygen transformation scenario to do just that:
          <list>
            <item>Open your generated ODD file in oXygen</item>
            <item>
              In the
              <ident>Document</ident>
              menu, choose
              <ident>Transformation</ident>
              ->
              <ident>Configure Transformation Scenario(s)</ident>
              , or type CTRL-SHIFT-C,
                     or click the spanner icon
              <!--(this one : <graphic url="spanner.png" height="7mm"/>)-->
              on the toolbar.
            </item>
            <item>
              A list of available transformation scenarios is displayed. Tick the box next
                     to those you want to apply: probably TEI ODD XHTML and TEI ODD to RELAXNG
                     Compact
            </item>
            <!-- <item><graphic url="scenarios.png" height="7cm"/>
           </item>-->
            <item>
              Click the
              <ident>Apply Associated</ident>
              button to start the
                     transformation(s); you can safely ignore the messages that scroll by in the
                     lower window
            </item>
            <item>
              All being well, XHTML will be displayed using your default browser, while
                     the RELAXNG Compact output will be saved in a folder called
              <ident>out</ident>
              ,
                     which oXygen will create in the current directory if necessary.
            </item>
          </list>
        </p>
        <p>
          You should of course check that the schema generated from this ODD does in fact
               validate all your corpus files correctly though it would be somewhat alarming if it
               did not. When you have some new files to add to your corpus, however, this process
               becomes very useful, whether you decide to maintain the encoding practices already
               established, or to expand them to cater for new usages in your new files. Maybe
               you'll need to add new values to the permitted range for one of your attributes?
               Maybe an attribute or element you thought you would never use needs to be restored to
               the ODD?
        </p>
        <p>
          Suppose for example that although your ODD says that the values of
          <att>type</att>
          if
               supplied on
          <gi>div</gi>
          should be
          <val>chapter</val>
          or
          <val>section</val>
          , your new
               material includes some
          <gi>div</gi>
          elements with a
          <att>type</att>
          of
          <val>book</val>
          . You might decide that this is a mistake and change the data, or
               you might decide that you need to modify the ODD. (Michael always used to say
          <q>
            If
                  there is a discrepancy between the text and the schema, in our world we trust the
                  text
          </q>
          ) Let's say you adopt the latter course. You need to locate the
          <gi>valList</gi>
          within the
          <gi>attDef</gi>
          concerned, and add a new
          <gi>valItem</gi>
          . So where your ODD perhaps looks like this:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec
              ident="div"
              mode="change">
              <attList>
                <attDef
                  ident="type"
                  mode="change">
                  <valList
                    mode="add"
                    type="closed">
                    <valItem ident="chapter"/>
                    <valItem ident="section"/>
                  </valList>
                </attDef>
              </attList>
            </elementSpec>
          </egXML>
          You need to change it to read
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec
              ident="div"
              mode="change">
              <attList>
                <attDef
                  ident="type"
                  mode="change">
                  <valList
                    mode="add"
                    type="closed">
                    <valItem ident="chapter"/>
                    <valItem ident="section"/>
                    <valItem ident="book"/>
                  </valList>
                </attDef>
              </attList>
            </elementSpec>
          </egXML>
        </p>
        <p>
          While you're there, you might like to document what you mean by each of these values,
               for the benefit of non-English speakers, or yourself when you have forgotten whether
          <soCalled>section</soCalled>
          s contain
          <soCalled>book</soCalled>
          s or vice versa.
               You can do this by adding one or more
          <gi>desc</gi>
          elements within the appropriate
          <gi>valItem</gi>
          , like this
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec
              ident="div"
              mode="change">
              <attList>
                <attDef
                  ident="type"
                  mode="change">
                  <valList
                    mode="add"
                    type="closed">
                    <valItem ident="chapter">
                      <desc xml:lang="en">
                        the smallest subdivisions
                                    of a text
                      </desc>
                      <desc xml:lang="fr">
                        les divisions les plus petites d'une
                                    texte
                      </desc>
                    </valItem>
                    <valItem ident="section">
                      <desc xml:lang="en">
                        a group of
                        <soCalled>chapter</soCalled>
                        s within a
                        <soCalled>book</soCalled>
                      </desc>
                      <desc xml:lang="fr">
                        un regroupement de
                        <soCalled>chapter</soCalled>
                        s au sein d'un
                        <soCalled>book</soCalled>
                      </desc>
                    </valItem>
                    <valItem ident="book">
                      <desc xml:lang="en">
                        the largest subdivisions of
                                    a text
                      </desc>
                      <desc xml:lang="fr">
                        les divisions les plus grandes d'une
                                    texte
                      </desc>
                    </valItem>
                  </valList>
                </attDef>
              </attList>
            </elementSpec>
          </egXML>
        </p>
        <p>
          Once you've made these changes, you might like to regenerate a schema from your ODD,
               and then check that oXygen will use the new features you added. When adding a
          <gi>div</gi>
          to a new document, for example, you should be offered a menu for the
          <att>type</att>
          attribute including the new values and their associated help text.
        </p>
        <p>
          Now take a look at the HTML
          <soCalled>mini-manual</soCalled>
          generated from your ODD.
               By default this will contain just an index of links pointing to detailed
               specifications for each of the elements and classes your corpus uses. These
               descriptions are modelled closely in appearance on the detailed specifications used
               in the Guidelines proper.
        </p>
        <p>
          By default, the examples, descriptions, and cross references supplied for each
               element will be just the same as those in the Guidelines. The content model and list
               of attributes however should reflect any changes proposed by your ODD.
        </p>
        <p>
          You might like to test this by replacing one or more of the usage examples provided
               for each element with examples taken from your own corpus.
        </p>
        <p>
          Open your generated ODD in oXygen and locate the
          <gi>elementSpec</gi>
          for the element
               you wish to change, if there is one. (If there isn't, you will need to add one
               yourself, of course.) For example, suppose I want to supply a better example for the
          <gi>hi</gi>
          element which has been included in my ODD. A declaration has been
               provided for this element deleting two global attributes which it does not use :
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec
              ident="hi"
              mode="change">
              <attList>
                <attDef
                  ident="facs"
                  mode="delete"/>
                <attDef
                  ident="resp"
                  mode="delete"/>
              </attList>
            </elementSpec>
          </egXML>
          My new usage example is supplied following the
          <gi>attList</gi>
          . It is encoded using
               the
          <gi>exemplum</gi>
          element, which contains an
          <gi>egXML</gi>
          element and
               (optionally) some additional paragraphs of discussion.
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <elementSpec
              ident="hi"
              mode="change">
              <attList>
                <attDef
                  ident="facs"
                  mode="delete"/>
                <attDef
                  ident="resp"
                  mode="delete"/>
              </attList>
              <exemplum>
                &lt;
                egXML xmlns="http://www.tei-c.org/ns/Examples"> Here's how I use
                        it
                <hi>my example</hi>
                &lt;
                /egXML>
              </exemplum>
            </elementSpec>
          </egXML>
          Further details about the
          <gi>exemplum</gi>
          element and its content are provided in
               the appropriate section of the Guidelines, of course. Note here that when used like
               this in a customization ODD, it replaces completely any existing
          <gi>exemplum</gi>
          element in the TEI source. You may like to modify your ODD like this, and regenerate
               the HTML minimanual to check.
        </p>
        <p>
          Before doing so, however, we suggest you also add some discussion explaining what
               your ODD is for, documenting its components and intended usage. This informal
               documentation can be as simple or complex as you want, and you can (of course) use
               all the range of elements provided by the TEI to express it. Add at least a
          <gi>div</gi>
          or two, with some
          <gi>head</gi>
          elements, some
          <gi>p</gi>
          s and some
          <gi>list</gi>
          s... You can also use some special tag documentation elements
               provided by the
          <ident>tagdocs</ident>
          module, which enable you to distinguish
               element and attribute names in the markup, to embed formal descriptions of specific
               elements in the prose, and many other things. Make sure that your ODD document is
               validated against a schema which includes these specialised elements however: the
               schema
          <ident>tei_odds</ident>
          in the
          <ident>exemplars</ident>
          directory is intended
               for this purpose.
        </p>
        <p>
          For example, you might expand your ODD to look like this:
          <egXML xmlns="http://www.tei-c.org/ns/Examples">
            <body>
              <div>
                <head>A minimal TEI schema for archival transcription</head>
                <p>
                  This schema proposes a minimal subset of TEI elements, adequate to basic
                           transcription of archival sources.
                </p>
                <p>
                  Each document is transcribed as a separate
                  <gi>text</gi>
                  element with its
                           own
                  <gi>teiHeader</gi>
                  . Subsections of the document are marked up using
                           the
                  <gi>div</gi>
                  element.
                </p>
                <p>
                  The following TEI elements are used to represent these components:
                  <specList>
                    <specDesc key="TEI"/>
                    <specDesc key="header"/>
                    <specDesc key="text"/>
                  </specList>
                </p>
                <!-- lots more prose and discussion and examples here-->
              </div>
              <div>
                <head>Formal Specification</head>
                <schemaSpec
                  ident="minimalSchema"
                  start="TEI">
                  <!-- declarations from your generated ODD here -->
                </schemaSpec>
              </div>
            </body>
          </egXML>
        </p>
        <p>
          When an ODD like this is processed, the HTML (or other document formats) generated
               from it by an ODD processor will contain all the text you see here. The element
          <gi>specDesc</gi>
          will however be replaced by the content of the
          <gi>desc</gi>
          element within the specification of the element indicated by its
          <att>key</att>
          attribute. The
          <gi>schemaSpec</gi>
          will also be processed, as you have already seen,
               to produce formal documentation. Give it a try!
        </p>
        <p>
          There are many other things you might do once you start editing your ODD. This
               tutorial just suggests a few that are likely to be particularly useful in the process
               of defining a useful schema for an existing set of TEI documents.
        </p>
        <p/>
      </div>
      <div>
        <head>Configurable parameters for the oddbyexample stylesheet</head>
        <p>
          Not all of them work... see
          <ptr target="https://github.com/TEIC/Stylesheets/issues/212"/>
        </p>
        <table>
          <row role="label">
            <cell>Parameter</cell>
            <cell>Function</cell>
            <cell>Default</cell>
          </row>
          <row>
            <cell>corpus</cell>
            <cell>path to directory containing input files</cell>
            <cell>./</cell>
          </row>
          <row>
            <cell>schema</cell>
            <cell>name for generated schema</cell>
            <cell>oddbyexample</cell>
          </row>
          <row>
            <cell>corpusList</cell>
            <cell>process only these input files</cell>
            <cell>(no constraint)</cell>
          </row>
          <row>
            <cell>prefix</cell>
            <cell>process only files with names starting like this</cell>
            <cell>(no constraint)</cell>
          </row>
          <row>
            <cell>suffix</cell>
            <cell>process only files with extensions like this</cell>
            <cell>xml</cell>
          </row>
          <row>
            <cell>defaultSource</cell>
            <cell>path to reference TEI declarations</cell>
            <cell>http://www.tei-c.org/Vault/P5/current/xml/tei/odd/p5subset.xml</cell>
          </row>
          <row>
            <cell>keepGlobals</cell>
            <cell>whether to enumerate all global attributes</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>attributeList</cell>
            <cell>specific attributes whose values should be enumerated</cell>
            <cell>(none)</cell>
          </row>
          <row>
            <cell>enumerateRend</cell>
            <cell>whether to enumerate values used for rendition</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>enumerateType</cell>
            <cell>whether to enumerate values used for type</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>includeHeader</cell>
            <cell>whether to enumerate attributes of elements in TEI headers</cell>
            <cell>true</cell>
          </row>
          <row>
            <cell>processNonTEI</cell>
            <cell>whether to process non-TEI elements</cell>
            <cell>false</cell>
          </row>
          <!--     <row><cell>method</cell><cell>should generated moduleRefs use @include or @except</cell><cell>include</cell></row>
     -->
          <row>
            <cell>debug</cell>
            <cell>whether to print debugging information</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>verbose</cell>
            <cell>whether to produce verbose messages</cell>
            <cell>false</cell>
          </row>
        </table>
      </div>
    </body>
  </text>
</TEI>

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
@@ -1,1 +1,442 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='UTF-8' ?>
+<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml" schematypens="http://relaxng.org/ns/structure/1.0"?>
+<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml"
+	schematypens="http://purl.oclc.org/dsdl/schematron"?>
+<TEI xmlns='http://www.tei-c.org/ns/1.0'>
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title>How to Make an ODD Automagically</title>
+        <author>Lou Burnard</author>
+      </titleStmt>
+      <publicationStmt>
+        <p>Unpublished draft tutorial</p>
+      </publicationStmt>
+      <sourceDesc>
+        <p>Born digital</p>
+      </sourceDesc>
+    </fileDesc>
+    <revisionDesc>
+      <change when='2017-01-03'>First completish version
+         </change>
+    </revisionDesc>
+  </teiHeader>
+  <text>
+    <body>
+      <p>We keep telling you to make an ODD for your project. Surely there must be a way of
+            kickstarting the process automatically? Of course there is. This Guide shows you how
+            to generate an ODD automatically from a corpus of existing TEI P5 documents, and makes some
+            suggestions about how you might want to improve it.</p>
+      <div>
+        <head>Setting up the ODD by Example Stylesheet</head>
+        <p>The TEI provides a utility called <ident>ODD By Example</ident> which will process a set of existing
+               TEI documents and extract from them a description of the TEI elements and classes
+               they use. This utility is an XSLT stylesheet, forming part of the standard TEI
+               Stylesheet package. You will find it in the file
+                  <ident>tools/oddbyexample.xsl</ident>, within whatever folder you have used to
+               install the Stylesheet package; on a typical Linux system, this will be called
+                  <ident>/usr/share/xml/tei/stylesheet</ident>. We don't describe here how to
+               install the Stylesheet package.</p>
+        <p>It is a little different from the typical XSLT stylesheet
+               in that it is designed to process a large number of separate documents rather than a
+               single one. You control its input and output by means of parameters which must be
+               passed to the XSLT processor in slightly differing ways depending on the processing
+               environment. For example, you could run the stylesheet at the command line, using a
+               command such as <ident>saxon</ident> directly, or you could run it within the oXygen
+               framework, having first set up an appropriate <term>transformation scenario</term>. </p>
+        <p>If you are used to working at the command line, this may be the quickest and simplest
+               option. To process all the TEI files in a directory called
+                  <ident>/home/me/myTEICorpus</ident> and produce a sample ODD file called
+                  <ident>myGenerated.odd</ident> in the current directory, you would issue a command
+               like the following: <code
+        >saxon  -it:main -o:myGenerated.odd  /usr/share/xml/tei/stylesheet/tools/oddbyexample.xsl
+                 corpus=/home/me/myCorpus </code>
+            </p>
+        <p>(In case you are wondering, the <code>-it</code> option tells saxon which template in
+               the stylesheet should be processed first.)</p>
+        <p>To define an appropriate oXygen transformation scenario for the same files, you would
+               proceed as follows: <list>
+          <item>In oXygen, open any TEI XML file in the <ident>/home/me/myTEICorpus</ident>
+                     folder</item>
+          <item>Choose <ident>Transformation -> Configure Transformation Scenario(s)</ident>
+                     from the<ident> Document</ident> menu</item>
+          <item>Click <ident>New</ident> and choose "XML Transformation with XSLT"</item>
+          <item>Give your scenario a name (<ident>oddByExample</ident> for example)</item>
+          <item>Leave <ident>XML URL</ident> as it is. Change <ident>XSL URL</ident> to point to the stylesheet
+                        <ident>oddbyexample.xsl</ident> in your TEI Framework directory directory.
+                     Enter <code>${frameworks}/tei/xml/tei/stylesheet/tools/oddbyexample.xsl</code> to find
+                     it (yes, there <emph>are</emph> meant to be two <code>tei</code>s in that path)</item>
+          <item>Choose <ident>Saxon-PE 9.4.0.4</ident> as processor</item>
+          <item>Click the little yellow wheel next to this window to select Advanced
+                     Options: you need to set <ident>Template("-it")</ident> to <code>main</code>
+                  </item>
+          <item>Click the <ident>Parameters</ident> button : you need to set the
+                        <code>corpus</code> parameter to contain the full name of the folder which
+                     you want to analyse. Assuming you opened one of its files in the first step
+                     above, just set the parameter to <code>${cfd}</code> and click OK </item>
+          <item>Now select the <ident>Output</ident> tab ... <list>
+            <item>In the <ident>Save as</ident> window supply an output filename such as
+                           generated.odd </item>
+            <item>Tick the <ident>Open in editor</ident> box </item>
+            <item>Select the XML radio button underneath <ident>Show in results view
+                              as</ident> and click OK</item>
+          </list>
+                  </item>
+          <item>Launch the transformation by clicking the <ident>Apply Associated</ident>
+                     button</item>
+        </list>
+              </p>
+        <p>Once you have defined this transformation scenario, you can use it as often as you
+               like with any collection of files. You don't need to go through the whole of the
+               above rigmarole every time! Next time round, proceed as follows: <list>
+          <item>In oXygen, open any TEI XML file in the collection you want to process </item>
+          <item>Choose <ident>Transformation -> Configure Transformation Scenario(s)</ident>
+                     from the<ident> Document</ident> menu as before </item>
+          <item>You should see the Scenario you just defined in the list of "Global"
+                     scenarios. Check the box next to it and click the <ident>Apply
+                        Associated</ident> button</item>
+        </list></p>
+        <p>Once this association has been made, every time you open that TEI XML file in oXygen, you can rerun
+               the transformation, just by clicking the big red triangle on the tool bar (or typing CTRL-SHIFT-T, or selecting
+               Document - Transformation - Apply Transformation Scenario)</p>
+        <p>You can also edit the scenario, for example by changing the value of the parameters
+               passed on to the stylesheet, or by changing the output options. See below for a list
+               of the parameters you can modify.</p>
+      </div>
+      <div>
+        <head>Understanding the output</head>
+        <p>The ODD generated by <ident>oddbyexample</ident> looks a bit strange at first. 
+               Scan the generated ODD for <gi>moduleRef</gi> elements, since these are
+               particularly useful. You should see lines like the following
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <moduleRef key='namesdates' include='persName listPerson person' />
+        </egXML>
+                This tells me that my corpus uses the elements <gi>persName</gi>,
+                  <gi>listPerson</gi> and <gi>person</gi> which are supplied by the TEI module
+                  <ident>namesdates</ident>. No other element from that module is used in my corpus. </p>
+        <p>However, my ODD also contains many lines which are less useful. For example, if one of
+               the global attributes (such as @corresp) has been used on just one of the elements in
+               your corpus, the generated ODD has to delete it explicitly from every element on
+               which it is <emph>not</emph> been used. More annoyingly, perhaps, the generated ODD
+               always contains declarations of all module-specific classes whether or not elements
+               from that module have actually been used. The declarations have no effect on the
+               generated schema, but they make it harder to understand what the ODD itself is doing.</p>
+        <p>
+               More usefully, the generated ODD can tell you about the values which are actually
+               used for attributes (such as <att>type</att>) which are of datatype
+               teidata.enumerated.</p>
+        <p>Here's an example of the sort of thing I mean:
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <elementSpec ident='persName' mode='change'>
+            <attList>
+              <attDef ident='corresp' mode='delete' />
+              <attDef ident='when' mode='delete' />
+              <attDef ident='notBefore' mode='delete' />
+              <attDef ident='notAfter' mode='delete' />
+              <attDef ident='key' mode='delete' />
+              <attDef ident='type' mode='change'>
+                <valList mode='add' type='closed'>
+                  <valItem ident='actor' />
+                </valList>
+              </attDef>
+              <attDef ident='subtype' mode='delete' />
+            </attList>
+          </elementSpec>
+        </egXML>
+                This specification tells me that in my corpus the only value actually specified for
+               the attribute <att>type</att> on the element <gi>persName</gi> is <val>actor</val>.
+               Other instances of this element might not specify a <att>type</att> at all, of
+               course, but this is the only value actually used. It also tells me that most of the
+               other attributes made available by classes of which <gi>persName</gi> is a member are
+               never actually used. For example, the attributes <att>when</att>,
+                  <att>notBefore</att> and <att>notAfter</att> are all supplied by the class
+                  <ident>att.datable</ident>, of which <gi>persName</gi> is a member. These
+               attributes are not used on any instance of <gi>persName</gi> in my corpus. They are
+               however used on instances of at least one other member of that class (<gi>date</gi>
+               in fact) and so the attribute class itself cannot be deleted from the ODD. Instead,
+               as we see here, they must be explicitly deleted from each element which does not use
+               them.</p>
+      </div>
+      <div>
+        <head>Using and improving a generated ODD</head>
+        <p>What can we do with this ODD file, other than study it as a witness to the follies of
+               our encoders? We can of course process it to generate a schema and a mini-manual
+               documenting our practice, just like any other ODD. Here's a reminder of how to set up
+               an oXygen transformation scenario to do just that: <list>
+          <item>Open your generated ODD file in oXygen</item>
+          <item>In the <ident>Document</ident> menu, choose <ident>Transformation</ident> ->
+                        <ident>Configure Transformation Scenario(s)</ident>, or type CTRL-SHIFT-C,
+                     or click the spanner icon
+                     <!--(this one : <graphic url="spanner.png" height="7mm"/>)--> on the toolbar. </item>
+          <item>A list of available transformation scenarios is displayed. Tick the box next
+                     to those you want to apply: probably TEI ODD XHTML and TEI ODD to RELAXNG
+                     Compact</item>
+          <!-- <item><graphic url="scenarios.png" height="7cm"/>
+           </item>-->
+          <item>Click the <ident>Apply Associated</ident> button to start the
+                     transformation(s); you can safely ignore the messages that scroll by in the
+                     lower window</item>
+          <item>All being well, XHTML will be displayed using your default browser, while
+                     the RELAXNG Compact output will be saved in a folder called <ident>out</ident>,
+                     which oXygen will create in the current directory if necessary. </item>
+        </list></p>
+        <p>You should of course check that the schema generated from this ODD does in fact
+               validate all your corpus files correctly though it would be somewhat alarming if it
+               did not. When you have some new files to add to your corpus, however, this process
+               becomes very useful, whether you decide to maintain the encoding practices already
+               established, or to expand them to cater for new usages in your new files. Maybe
+               you'll need to add new values to the permitted range for one of your attributes?
+               Maybe an attribute or element you thought you would never use needs to be restored to
+               the ODD?</p>
+        <p>Suppose for example that although your ODD says that the values of <att>type</att> if
+               supplied on <gi>div</gi> should be <val>chapter</val> or <val>section</val>, your new
+               material includes some <gi>div</gi> elements with a <att>type</att> of
+                  <val>book</val>. You might decide that this is a mistake and change the data, or
+               you might decide that you need to modify the ODD. (Michael always used to say <q>If
+                  there is a discrepancy between the text and the schema, in our world we trust the
+                  text</q>) Let's say you adopt the latter course. You need to locate the
+                  <gi>valList</gi> within the <gi>attDef</gi> concerned, and add a new
+                  <gi>valItem</gi>. So where your ODD perhaps looks like this:
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <elementSpec ident='div' mode='change'>
+            <attList>
+              <attDef ident='type' mode='change'>
+                <valList mode='add' type='closed'>
+                  <valItem ident='chapter' />
+                  <valItem ident='section' />
+                </valList>
+              </attDef>
+            </attList>
+          </elementSpec>
+        </egXML>
+                You need to change it to read
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <elementSpec ident='div' mode='change'>
+            <attList>
+              <attDef ident='type' mode='change'>
+                <valList mode='add' type='closed'>
+                  <valItem ident='chapter' />
+                  <valItem ident='section' />
+                  <valItem ident='book' />
+                </valList>
+              </attDef>
+            </attList>
+          </elementSpec>
+        </egXML>
+            </p>
+        <p>While you're there, you might like to document what you mean by each of these values,
+               for the benefit of non-English speakers, or yourself when you have forgotten whether
+                  <soCalled>section</soCalled>s contain <soCalled>book</soCalled>s or vice versa.
+               You can do this by adding one or more <gi>desc</gi> elements within the appropriate
+                  <gi>valItem</gi>, like this
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <elementSpec ident='div' mode='change'>
+            <attList>
+              <attDef ident='type' mode='change'>
+                <valList mode='add' type='closed'>
+                  <valItem ident='chapter'>
+                    <desc xml:lang='en'>the smallest subdivisions
+                                    of a text</desc>
+                    <desc xml:lang='fr'>les divisions les plus petites d'une
+                                    texte</desc>
+                  </valItem>
+                  <valItem ident='section'>
+                    <desc xml:lang='en'>a group of
+                                       <soCalled>chapter</soCalled>s within a
+                                       <soCalled>book</soCalled></desc>
+                    <desc xml:lang='fr'>un regroupement de
+                                    <soCalled>chapter</soCalled>s au sein d'un
+                                       <soCalled>book</soCalled></desc>
+                  </valItem>
+                  <valItem ident='book'>
+                    <desc xml:lang='en'>the largest subdivisions of
+                                    a text</desc>
+                    <desc xml:lang='fr'>les divisions les plus grandes d'une
+                                    texte</desc>
+                  </valItem>
+                </valList>
+              </attDef>
+            </attList>
+          </elementSpec>
+        </egXML>
+            </p>
+        <p>Once you've made these changes, you might like to regenerate a schema from your ODD,
+               and then check that oXygen will use the new features you added. When adding a
+                  <gi>div</gi> to a new document, for example, you should be offered a menu for the
+                  <att>type</att> attribute including the new values and their associated help text. </p>
+        <p>Now take a look at the HTML <soCalled>mini-manual</soCalled> generated from your ODD.
+               By default this will contain just an index of links pointing to detailed
+               specifications for each of the elements and classes your corpus uses. These
+               descriptions are modelled closely in appearance on the detailed specifications used
+               in the Guidelines proper. </p>
+        <p>By default, the examples, descriptions, and cross references supplied for each
+               element will be just the same as those in the Guidelines. The content model and list
+               of attributes however should reflect any changes proposed by your ODD. </p>
+        <p>You might like to test this by replacing one or more of the usage examples provided
+               for each element with examples taken from your own corpus.</p>
+        <p>Open your generated ODD in oXygen and locate the <gi>elementSpec</gi> for the element
+               you wish to change, if there is one. (If there isn't, you will need to add one
+               yourself, of course.) For example, suppose I want to supply a better example for the
+                  <gi>hi</gi> element which has been included in my ODD. A declaration has been
+               provided for this element deleting two global attributes which it does not use :
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <elementSpec ident='hi' mode='change'>
+            <attList>
+              <attDef ident='facs' mode='delete' />
+              <attDef ident='resp' mode='delete' />
+            </attList>
+          </elementSpec>
+        </egXML>
+                My new usage example is supplied following the <gi>attList</gi>. It is encoded using
+               the <gi>exemplum</gi> element, which contains an <gi>egXML</gi> element and
+               (optionally) some additional paragraphs of discussion.
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <elementSpec ident='hi' mode='change'>
+            <attList>
+              <attDef ident='facs' mode='delete' />
+              <attDef ident='resp' mode='delete' />
+            </attList>
+            <exemplum> &lt;egXML xmlns="http://www.tei-c.org/ns/Examples"> Here's how I use
+                        it <hi>my example</hi> &lt;/egXML> </exemplum>
+          </elementSpec>
+        </egXML>
+                Further details about the <gi>exemplum</gi> element and its content are provided in
+               the appropriate section of the Guidelines, of course. Note here that when used like
+               this in a customization ODD, it replaces completely any existing <gi>exemplum</gi>
+               element in the TEI source. You may like to modify your ODD like this, and regenerate
+               the HTML minimanual to check. </p>
+        <p>Before doing so, however, we suggest you also add some discussion explaining what
+               your ODD is for, documenting its components and intended usage. This informal
+               documentation can be as simple or complex as you want, and you can (of course) use
+               all the range of elements provided by the TEI to express it. Add at least a
+                  <gi>div</gi> or two, with some <gi>head</gi> elements, some <gi>p</gi>s and some
+                  <gi>list</gi>s... You can also use some special tag documentation elements
+               provided by the <ident>tagdocs</ident> module, which enable you to distinguish
+               element and attribute names in the markup, to embed formal descriptions of specific
+               elements in the prose, and many other things. Make sure that your ODD document is
+               validated against a schema which includes these specialised elements however: the
+               schema <ident>tei_odds</ident> in the <ident>exemplars</ident> directory is intended
+               for this purpose. </p>
+        <p>For example, you might expand your ODD to look like this:
+               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
+          <body>
+            <div>
+              <head>A minimal TEI schema for archival transcription</head>
+              <p>This schema proposes a minimal subset of TEI elements, adequate to basic
+                           transcription of archival sources. </p>
+              <p>Each document is transcribed as a separate <gi>text</gi> element with its
+                           own <gi>teiHeader</gi>. Subsections of the document are marked up using
+                           the <gi>div</gi> element. </p>
+              <p>The following TEI elements are used to represent these components: <specList>
+                <specDesc key='TEI' />
+                <specDesc key='header' />
+                <specDesc key='text' />
+              </specList></p>
+              <!-- lots more prose and discussion and examples here-->
+            </div>
+            <div>
+              <head>Formal Specification</head>
+              <schemaSpec ident='minimalSchema' start='TEI'>
+                <!-- declarations from your generated ODD here -->
+              </schemaSpec>
+            </div>
+          </body>
+        </egXML>
+            </p>
+        <p>When an ODD like this is processed, the HTML (or other document formats) generated
+               from it by an ODD processor will contain all the text you see here. The element
+                  <gi>specDesc</gi> will however be replaced by the content of the <gi>desc</gi>
+               element within the specification of the element indicated by its <att>key</att>
+               attribute. The <gi>schemaSpec</gi> will also be processed, as you have already seen,
+               to produce formal documentation. Give it a try! </p>
+        <p>There are many other things you might do once you start editing your ODD. This
+               tutorial just suggests a few that are likely to be particularly useful in the process
+               of defining a useful schema for an existing set of TEI documents. </p>
+        <p />
+      </div>
+      <div>
+        <head>Configurable parameters for the oddbyexample stylesheet</head>
+        <p>Not all of them work... see <ptr target='https://github.com/TEIC/Stylesheets/issues/212' /></p>
+        <table>
+          <row role='label'>
+            <cell>Parameter</cell>
+            <cell>Function</cell>
+            <cell>Default</cell>
+          </row>
+          <row>
+            <cell>corpus</cell>
+            <cell>path to directory containing input files</cell>
+            <cell>./</cell>
+          </row>
+          <row>
+            <cell>schema</cell>
+            <cell>name for generated schema</cell>
+            <cell>oddbyexample</cell>
+          </row>
+          <row>
+            <cell>corpusList</cell>
+            <cell>process only these input files</cell>
+            <cell>(no constraint)</cell>
+          </row>
+          <row>
+            <cell>prefix</cell>
+            <cell>process only files with names starting like this</cell>
+            <cell>(no constraint)</cell>
+          </row>
+          <row>
+            <cell>suffix</cell>
+            <cell>process only files with extensions like this</cell>
+            <cell>xml</cell>
+          </row>
+          <row>
+            <cell>defaultSource</cell>
+            <cell>path to reference TEI declarations</cell>
+            <cell>http://www.tei-c.org/Vault/P5/current/xml/tei/odd/p5subset.xml</cell>
+          </row>
+          <row>
+            <cell>keepGlobals</cell>
+            <cell>whether to enumerate all global attributes</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>attributeList</cell>
+            <cell>specific attributes whose values should be enumerated</cell>
+            <cell>(none)</cell>
+          </row>
+          <row>
+            <cell>enumerateRend</cell>
+            <cell>whether to enumerate values used for rendition</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>enumerateType</cell>
+            <cell>whether to enumerate values used for type</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>includeHeader</cell>
+            <cell>whether to enumerate attributes of elements in TEI headers</cell>
+            <cell>true</cell>
+          </row>
+          <row>
+            <cell>processNonTEI</cell>
+            <cell>whether to process non-TEI elements</cell>
+            <cell>false</cell>
+          </row>
+          <!--     <row><cell>method</cell><cell>should generated moduleRefs use @include or @except</cell><cell>include</cell></row>
+     -->
+          <row>
+            <cell>debug</cell>
+            <cell>whether to print debugging information</cell>
+            <cell>false</cell>
+          </row>
+          <row>
+            <cell>verbose</cell>
+            <cell>whether to produce verbose messages</cell>
+            <cell>false</cell>
+          </row>
+        </table>
+      </div>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml" schematypens="http://relaxng.org/ns/structure/1.0"?>
<?xml-model href="http://www.tei-c.org/release/xml/tei/custom/schema/relaxng/tei_odds.rng" type="application/xml"
	schematypens="http://purl.oclc.org/dsdl/schematron"?>
<TEI xmlns='http://www.tei-c.org/ns/1.0'>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>How to Make an ODD Automagically</title>
        <author>Lou Burnard</author>
      </titleStmt>
      <publicationStmt>
        <p>Unpublished draft tutorial</p>
      </publicationStmt>
      <sourceDesc>
        <p>Born digital</p>
      </sourceDesc>
    </fileDesc>
    <revisionDesc>
      <change when='2017-01-03'>First completish version
         </change>
    </revisionDesc>
  </teiHeader>
  <text>
    <body>
      <p>We keep telling you to make an ODD for your project. Surely there must be a way of
            kickstarting the process automatically? Of course there is. This Guide shows you how
            to generate an ODD automatically from a corpus of existing TEI P5 documents, and makes some
            suggestions about how you might want to improve it.</p>
      <div>
        <head>Setting up the ODD by Example Stylesheet</head>
        <p>The TEI provides a utility called <ident>ODD By Example</ident> which will process a set of existing
               TEI documents and extract from them a description of the TEI elements and classes
               they use. This utility is an XSLT stylesheet, forming part of the standard TEI
               Stylesheet package. You will find it in the file
                  <ident>tools/oddbyexample.xsl</ident>, within whatever folder you have used to
               install the Stylesheet package; on a typical Linux system, this will be called
                  <ident>/usr/share/xml/tei/stylesheet</ident>. We don't describe here how to
               install the Stylesheet package.</p>
        <p>It is a little different from the typical XSLT stylesheet
               in that it is designed to process a large number of separate documents rather than a
               single one. You control its input and output by means of parameters which must be
               passed to the XSLT processor in slightly differing ways depending on the processing
               environment. For example, you could run the stylesheet at the command line, using a
               command such as <ident>saxon</ident> directly, or you could run it within the oXygen
               framework, having first set up an appropriate <term>transformation scenario</term>. </p>
        <p>If you are used to working at the command line, this may be the quickest and simplest
               option. To process all the TEI files in a directory called
                  <ident>/home/me/myTEICorpus</ident> and produce a sample ODD file called
                  <ident>myGenerated.odd</ident> in the current directory, you would issue a command
               like the following: <code
        >saxon  -it:main -o:myGenerated.odd  /usr/share/xml/tei/stylesheet/tools/oddbyexample.xsl
                 corpus=/home/me/myCorpus </code>
            </p>
        <p>(In case you are wondering, the <code>-it</code> option tells saxon which template in
               the stylesheet should be processed first.)</p>
        <p>To define an appropriate oXygen transformation scenario for the same files, you would
               proceed as follows: <list>
          <item>In oXygen, open any TEI XML file in the <ident>/home/me/myTEICorpus</ident>
                     folder</item>
          <item>Choose <ident>Transformation -> Configure Transformation Scenario(s)</ident>
                     from the<ident> Document</ident> menu</item>
          <item>Click <ident>New</ident> and choose "XML Transformation with XSLT"</item>
          <item>Give your scenario a name (<ident>oddByExample</ident> for example)</item>
          <item>Leave <ident>XML URL</ident> as it is. Change <ident>XSL URL</ident> to point to the stylesheet
                        <ident>oddbyexample.xsl</ident> in your TEI Framework directory directory.
                     Enter <code>${frameworks}/tei/xml/tei/stylesheet/tools/oddbyexample.xsl</code> to find
                     it (yes, there <emph>are</emph> meant to be two <code>tei</code>s in that path)</item>
          <item>Choose <ident>Saxon-PE 9.4.0.4</ident> as processor</item>
          <item>Click the little yellow wheel next to this window to select Advanced
                     Options: you need to set <ident>Template("-it")</ident> to <code>main</code>
                  </item>
          <item>Click the <ident>Parameters</ident> button : you need to set the
                        <code>corpus</code> parameter to contain the full name of the folder which
                     you want to analyse. Assuming you opened one of its files in the first step
                     above, just set the parameter to <code>${cfd}</code> and click OK </item>
          <item>Now select the <ident>Output</ident> tab ... <list>
            <item>In the <ident>Save as</ident> window supply an output filename such as
                           generated.odd </item>
            <item>Tick the <ident>Open in editor</ident> box </item>
            <item>Select the XML radio button underneath <ident>Show in results view
                              as</ident> and click OK</item>
          </list>
                  </item>
          <item>Launch the transformation by clicking the <ident>Apply Associated</ident>
                     button</item>
        </list>
              </p>
        <p>Once you have defined this transformation scenario, you can use it as often as you
               like with any collection of files. You don't need to go through the whole of the
               above rigmarole every time! Next time round, proceed as follows: <list>
          <item>In oXygen, open any TEI XML file in the collection you want to process </item>
          <item>Choose <ident>Transformation -> Configure Transformation Scenario(s)</ident>
                     from the<ident> Document</ident> menu as before </item>
          <item>You should see the Scenario you just defined in the list of "Global"
                     scenarios. Check the box next to it and click the <ident>Apply
                        Associated</ident> button</item>
        </list></p>
        <p>Once this association has been made, every time you open that TEI XML file in oXygen, you can rerun
               the transformation, just by clicking the big red triangle on the tool bar (or typing CTRL-SHIFT-T, or selecting
               Document - Transformation - Apply Transformation Scenario)</p>
        <p>You can also edit the scenario, for example by changing the value of the parameters
               passed on to the stylesheet, or by changing the output options. See below for a list
               of the parameters you can modify.</p>
      </div>
      <div>
        <head>Understanding the output</head>
        <p>The ODD generated by <ident>oddbyexample</ident> looks a bit strange at first. 
               Scan the generated ODD for <gi>moduleRef</gi> elements, since these are
               particularly useful. You should see lines like the following
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <moduleRef key='namesdates' include='persName listPerson person' />
        </egXML>
                This tells me that my corpus uses the elements <gi>persName</gi>,
                  <gi>listPerson</gi> and <gi>person</gi> which are supplied by the TEI module
                  <ident>namesdates</ident>. No other element from that module is used in my corpus. </p>
        <p>However, my ODD also contains many lines which are less useful. For example, if one of
               the global attributes (such as @corresp) has been used on just one of the elements in
               your corpus, the generated ODD has to delete it explicitly from every element on
               which it is <emph>not</emph> been used. More annoyingly, perhaps, the generated ODD
               always contains declarations of all module-specific classes whether or not elements
               from that module have actually been used. The declarations have no effect on the
               generated schema, but they make it harder to understand what the ODD itself is doing.</p>
        <p>
               More usefully, the generated ODD can tell you about the values which are actually
               used for attributes (such as <att>type</att>) which are of datatype
               teidata.enumerated.</p>
        <p>Here's an example of the sort of thing I mean:
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <elementSpec ident='persName' mode='change'>
            <attList>
              <attDef ident='corresp' mode='delete' />
              <attDef ident='when' mode='delete' />
              <attDef ident='notBefore' mode='delete' />
              <attDef ident='notAfter' mode='delete' />
              <attDef ident='key' mode='delete' />
              <attDef ident='type' mode='change'>
                <valList mode='add' type='closed'>
                  <valItem ident='actor' />
                </valList>
              </attDef>
              <attDef ident='subtype' mode='delete' />
            </attList>
          </elementSpec>
        </egXML>
                This specification tells me that in my corpus the only value actually specified for
               the attribute <att>type</att> on the element <gi>persName</gi> is <val>actor</val>.
               Other instances of this element might not specify a <att>type</att> at all, of
               course, but this is the only value actually used. It also tells me that most of the
               other attributes made available by classes of which <gi>persName</gi> is a member are
               never actually used. For example, the attributes <att>when</att>,
                  <att>notBefore</att> and <att>notAfter</att> are all supplied by the class
                  <ident>att.datable</ident>, of which <gi>persName</gi> is a member. These
               attributes are not used on any instance of <gi>persName</gi> in my corpus. They are
               however used on instances of at least one other member of that class (<gi>date</gi>
               in fact) and so the attribute class itself cannot be deleted from the ODD. Instead,
               as we see here, they must be explicitly deleted from each element which does not use
               them.</p>
      </div>
      <div>
        <head>Using and improving a generated ODD</head>
        <p>What can we do with this ODD file, other than study it as a witness to the follies of
               our encoders? We can of course process it to generate a schema and a mini-manual
               documenting our practice, just like any other ODD. Here's a reminder of how to set up
               an oXygen transformation scenario to do just that: <list>
          <item>Open your generated ODD file in oXygen</item>
          <item>In the <ident>Document</ident> menu, choose <ident>Transformation</ident> ->
                        <ident>Configure Transformation Scenario(s)</ident>, or type CTRL-SHIFT-C,
                     or click the spanner icon
                     <!--(this one : <graphic url="spanner.png" height="7mm"/>)--> on the toolbar. </item>
          <item>A list of available transformation scenarios is displayed. Tick the box next
                     to those you want to apply: probably TEI ODD XHTML and TEI ODD to RELAXNG
                     Compact</item>
          <!-- <item><graphic url="scenarios.png" height="7cm"/>
           </item>-->
          <item>Click the <ident>Apply Associated</ident> button to start the
                     transformation(s); you can safely ignore the messages that scroll by in the
                     lower window</item>
          <item>All being well, XHTML will be displayed using your default browser, while
                     the RELAXNG Compact output will be saved in a folder called <ident>out</ident>,
                     which oXygen will create in the current directory if necessary. </item>
        </list></p>
        <p>You should of course check that the schema generated from this ODD does in fact
               validate all your corpus files correctly though it would be somewhat alarming if it
               did not. When you have some new files to add to your corpus, however, this process
               becomes very useful, whether you decide to maintain the encoding practices already
               established, or to expand them to cater for new usages in your new files. Maybe
               you'll need to add new values to the permitted range for one of your attributes?
               Maybe an attribute or element you thought you would never use needs to be restored to
               the ODD?</p>
        <p>Suppose for example that although your ODD says that the values of <att>type</att> if
               supplied on <gi>div</gi> should be <val>chapter</val> or <val>section</val>, your new
               material includes some <gi>div</gi> elements with a <att>type</att> of
                  <val>book</val>. You might decide that this is a mistake and change the data, or
               you might decide that you need to modify the ODD. (Michael always used to say <q>If
                  there is a discrepancy between the text and the schema, in our world we trust the
                  text</q>) Let's say you adopt the latter course. You need to locate the
                  <gi>valList</gi> within the <gi>attDef</gi> concerned, and add a new
                  <gi>valItem</gi>. So where your ODD perhaps looks like this:
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <elementSpec ident='div' mode='change'>
            <attList>
              <attDef ident='type' mode='change'>
                <valList mode='add' type='closed'>
                  <valItem ident='chapter' />
                  <valItem ident='section' />
                </valList>
              </attDef>
            </attList>
          </elementSpec>
        </egXML>
                You need to change it to read
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <elementSpec ident='div' mode='change'>
            <attList>
              <attDef ident='type' mode='change'>
                <valList mode='add' type='closed'>
                  <valItem ident='chapter' />
                  <valItem ident='section' />
                  <valItem ident='book' />
                </valList>
              </attDef>
            </attList>
          </elementSpec>
        </egXML>
            </p>
        <p>While you're there, you might like to document what you mean by each of these values,
               for the benefit of non-English speakers, or yourself when you have forgotten whether
                  <soCalled>section</soCalled>s contain <soCalled>book</soCalled>s or vice versa.
               You can do this by adding one or more <gi>desc</gi> elements within the appropriate
                  <gi>valItem</gi>, like this
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <elementSpec ident='div' mode='change'>
            <attList>
              <attDef ident='type' mode='change'>
                <valList mode='add' type='closed'>
                  <valItem ident='chapter'>
                    <desc xml:lang='en'>the smallest subdivisions
                                    of a text</desc>
                    <desc xml:lang='fr'>les divisions les plus petites d'une
                                    texte</desc>
                  </valItem>
                  <valItem ident='section'>
                    <desc xml:lang='en'>a group of
                                       <soCalled>chapter</soCalled>s within a
                                       <soCalled>book</soCalled></desc>
                    <desc xml:lang='fr'>un regroupement de
                                    <soCalled>chapter</soCalled>s au sein d'un
                                       <soCalled>book</soCalled></desc>
                  </valItem>
                  <valItem ident='book'>
                    <desc xml:lang='en'>the largest subdivisions of
                                    a text</desc>
                    <desc xml:lang='fr'>les divisions les plus grandes d'une
                                    texte</desc>
                  </valItem>
                </valList>
              </attDef>
            </attList>
          </elementSpec>
        </egXML>
            </p>
        <p>Once you've made these changes, you might like to regenerate a schema from your ODD,
               and then check that oXygen will use the new features you added. When adding a
                  <gi>div</gi> to a new document, for example, you should be offered a menu for the
                  <att>type</att> attribute including the new values and their associated help text. </p>
        <p>Now take a look at the HTML <soCalled>mini-manual</soCalled> generated from your ODD.
               By default this will contain just an index of links pointing to detailed
               specifications for each of the elements and classes your corpus uses. These
               descriptions are modelled closely in appearance on the detailed specifications used
               in the Guidelines proper. </p>
        <p>By default, the examples, descriptions, and cross references supplied for each
               element will be just the same as those in the Guidelines. The content model and list
               of attributes however should reflect any changes proposed by your ODD. </p>
        <p>You might like to test this by replacing one or more of the usage examples provided
               for each element with examples taken from your own corpus.</p>
        <p>Open your generated ODD in oXygen and locate the <gi>elementSpec</gi> for the element
               you wish to change, if there is one. (If there isn't, you will need to add one
               yourself, of course.) For example, suppose I want to supply a better example for the
                  <gi>hi</gi> element which has been included in my ODD. A declaration has been
               provided for this element deleting two global attributes which it does not use :
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <elementSpec ident='hi' mode='change'>
            <attList>
              <attDef ident='facs' mode='delete' />
              <attDef ident='resp' mode='delete' />
            </attList>
          </elementSpec>
        </egXML>
                My new usage example is supplied following the <gi>attList</gi>. It is encoded using
               the <gi>exemplum</gi> element, which contains an <gi>egXML</gi> element and
               (optionally) some additional paragraphs of discussion.
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <elementSpec ident='hi' mode='change'>
            <attList>
              <attDef ident='facs' mode='delete' />
              <attDef ident='resp' mode='delete' />
            </attList>
            <exemplum> &lt;egXML xmlns="http://www.tei-c.org/ns/Examples"> Here's how I use
                        it <hi>my example</hi> &lt;/egXML> </exemplum>
          </elementSpec>
        </egXML>
                Further details about the <gi>exemplum</gi> element and its content are provided in
               the appropriate section of the Guidelines, of course. Note here that when used like
               this in a customization ODD, it replaces completely any existing <gi>exemplum</gi>
               element in the TEI source. You may like to modify your ODD like this, and regenerate
               the HTML minimanual to check. </p>
        <p>Before doing so, however, we suggest you also add some discussion explaining what
               your ODD is for, documenting its components and intended usage. This informal
               documentation can be as simple or complex as you want, and you can (of course) use
               all the range of elements provided by the TEI to express it. Add at least a
                  <gi>div</gi> or two, with some <gi>head</gi> elements, some <gi>p</gi>s and some
                  <gi>list</gi>s... You can also use some special tag documentation elements
               provided by the <ident>tagdocs</ident> module, which enable you to distinguish
               element and attribute names in the markup, to embed formal descriptions of specific
               elements in the prose, and many other things. Make sure that your ODD document is
               validated against a schema which includes these specialised elements however: the
               schema <ident>tei_odds</ident> in the <ident>exemplars</ident> directory is intended
               for this purpose. </p>
        <p>For example, you might expand your ODD to look like this:
               <egXML xmlns='http://www.tei-c.org/ns/Examples'>
          <body>
            <div>
              <head>A minimal TEI schema for archival transcription</head>
              <p>This schema proposes a minimal subset of TEI elements, adequate to basic
                           transcription of archival sources. </p>
              <p>Each document is transcribed as a separate <gi>text</gi> element with its
                           own <gi>teiHeader</gi>. Subsections of the document are marked up using
                           the <gi>div</gi> element. </p>
              <p>The following TEI elements are used to represent these components: <specList>
                <specDesc key='TEI' />
                <specDesc key='header' />
                <specDesc key='text' />
              </specList></p>
              <!-- lots more prose and discussion and examples here-->
            </div>
            <div>
              <head>Formal Specification</head>
              <schemaSpec ident='minimalSchema' start='TEI'>
                <!-- declarations from your generated ODD here -->
              </schemaSpec>
            </div>
          </body>
        </egXML>
            </p>
        <p>When an ODD like this is processed, the HTML (or other document formats) generated
               from it by an ODD processor will contain all the text you see here. The element
                  <gi>specDesc</gi> will however be replaced by the content of the <gi>desc</gi>
               element within the specification of the element indicated by its <att>key</att>
               attribute. The <gi>schemaSpec</gi> will also be processed, as you have already seen,
               to produce formal documentation. Give it a try! </p>
        <p>There are many other things you might do once you start editing your ODD. This
               tutorial just suggests a few that are likely to be particularly useful in the process
               of defining a useful schema for an existing set of TEI documents. </p>
        <p />
      </div>
      <div>
        <head>Configurable parameters for the oddbyexample stylesheet</head>
        <p>Not all of them work... see <ptr target='https://github.com/TEIC/Stylesheets/issues/212' /></p>
        <table>
          <row role='label'>
            <cell>Parameter</cell>
            <cell>Function</cell>
            <cell>Default</cell>
          </row>
          <row>
            <cell>corpus</cell>
            <cell>path to directory containing input files</cell>
            <cell>./</cell>
          </row>
          <row>
            <cell>schema</cell>
            <cell>name for generated schema</cell>
            <cell>oddbyexample</cell>
          </row>
          <row>
            <cell>corpusList</cell>
            <cell>process only these input files</cell>
            <cell>(no constraint)</cell>
          </row>
          <row>
            <cell>prefix</cell>
            <cell>process only files with names starting like this</cell>
            <cell>(no constraint)</cell>
          </row>
          <row>
            <cell>suffix</cell>
            <cell>process only files with extensions like this</cell>
            <cell>xml</cell>
          </row>
          <row>
            <cell>defaultSource</cell>
            <cell>path to reference TEI declarations</cell>
            <cell>http://www.tei-c.org/Vault/P5/current/xml/tei/odd/p5subset.xml</cell>
          </row>
          <row>
            <cell>keepGlobals</cell>
            <cell>whether to enumerate all global attributes</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>attributeList</cell>
            <cell>specific attributes whose values should be enumerated</cell>
            <cell>(none)</cell>
          </row>
          <row>
            <cell>enumerateRend</cell>
            <cell>whether to enumerate values used for rendition</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>enumerateType</cell>
            <cell>whether to enumerate values used for type</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>includeHeader</cell>
            <cell>whether to enumerate attributes of elements in TEI headers</cell>
            <cell>true</cell>
          </row>
          <row>
            <cell>processNonTEI</cell>
            <cell>whether to process non-TEI elements</cell>
            <cell>false</cell>
          </row>
          <!--     <row><cell>method</cell><cell>should generated moduleRefs use @include or @except</cell><cell>include</cell></row>
     -->
          <row>
            <cell>debug</cell>
            <cell>whether to print debugging information</cell>
            <cell>false</cell>
          </row>
          <row>
            <cell>verbose</cell>
            <cell>whether to produce verbose messages</cell>
            <cell>false</cell>
          </row>
        </table>
      </div>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
ERROR
`````
