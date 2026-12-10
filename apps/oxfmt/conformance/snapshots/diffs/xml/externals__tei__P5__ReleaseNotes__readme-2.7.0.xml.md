# externals/tei/P5/ReleaseNotes/readme-2.7.0.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -213,9 +213,11 @@
               type="class"
             >att.coordinated</name>, thus losing the
 	<att>start</att>, <att>ulx</att>, <att>uly</att>,
 	<att>lrx</att>, <att>lry</att>, and <att>points</att>
-	attributes, per <ptr target="https://sourceforge.net/p/tei/bugs/679/" />.</item>
+	attributes, per <ptr
+              target="https://sourceforge.net/p/tei/bugs/679/"
+            />.</item>
 
 	<item>The discussion of the content of
 	<gi>publicationStmt</gi> was altered to match the schema per
 	<ptr target="https://sourceforge.net/p/tei/bugs/685/" />.</item>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!--
Copyright TEI Consortium.
Dual-licensed under CC-by and BSD2 licences
See the file COPYING.txt for details
$Date$
$Id$
-->
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
	<title>TEI P5 version 2.7.0 release notes</title>
      </titleStmt>
      <editionStmt>
	<edition>
	  <date when="2014-09-16">16 September 2014</date>
	</edition>
      </editionStmt>
      <publicationStmt>
	<authority>The Text Encoding Initiative</authority>
      </publicationStmt>
      <sourceDesc>
	<p>created retrospectively from svn Change-Log and SourceForge trackers</p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <p>This version of the TEI Guidelines introduces new features
      and resolves a number of issues raised by the TEI community. As
      always, the majority of these changes and corrections are a
      consequence of feature requests or bugs reported by the TEI
      community using the SourceForge tracking system. If you find
      something you think needs to change in the TEI Guidelines,
      schemas, tools, or website, please submit a feature request or
      bug ticket at <ref
          target="http://tei.sf.net/"
        >http://tei.sf.net/</ref> for consideration. Lists of <ref
          target="http://sourceforge.net/p/tei/bugs/search/?q=status%3Aclosed-wont-fix+or+status%3Aclosed-rejected+or+status%3Aclosed-out-of-date+or+status%3Aclosed-accepted+or+status%3Aclosed-works-for-me+or+status%3Aclosed+or+status%3Aclosed-duplicate+or+status%3Aclosed-invalid+or+status%3Aclosed-fixed"
        >closed bugs</ref> and <ref
          target="http://sourceforge.net/p/tei/feature-requests/search/?q=status%3Aclosed-wont-fix+or+status%3Aclosed-later+or+status%3Aclosed-rejected+or+status%3Aclosed-out-of-date+or+status%3Aclosed-accepted+or+status%3Aclosed-remind+or+status%3Aclosed+or+status%3Aclosed-duplicate+or+status%3Aclosed-invalid+or+status%3Aclosed-fixed"
        >closed feature requests</ref> are available on the site. </p>

      <p>Some of the more noticeable changes in <ref
          target="http://www.tei-c.org/Vault/P5/2.7.0/doc/tei-p5-doc/en/html/index.html"
        >this release</ref> include: <list>
      <!-- Add items below here in the form of: <item><gi>stage</gi>
           now claims membership of att.placement (and thus gets the
           <att>place</att> attribute) as per <ptr
           target="https://sourceforge.net/p/tei/feature-requests/476/"
           />.</item>
      -->
      <item>Chapter 5 has been expanded to include new recommendations
      and suggestions for handling text directionality and writing
      modes, including vertical text.</item>

      <item>Bibliography links in the Guidelines now appear in a pop-up
      box on the same page instead of jumping to the Bibliography page
      (if you have Javascript enabled in your browser).</item>

      <item>The <gi>resp</gi> element now claims membership in <name
              type="class"
            >att.datable</name> per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/513/"
            />.</item>

      <item>The use of <gi>altIdentifier</gi> as a direct child of
      <gi>msPart</gi> is now deprecated per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/294/"
            />:
      to be removed 2016-09-09.</item>

      <item>Dozens of links to external resources that have moved or
      disappeared have been fixed or replaced.</item>

      <item>Global elements were added to the content model of
      <gi>personGrp</gi> so that it matches more closely the permitted
      content of <gi>person</gi>, per <ptr
              target="https://sourceforge.net/p/tei/bugs/648/"
            />.</item>

      <item><q>e-mail</q> is now consistently spelled <q>email</q> per
      <ptr target="https://sourceforge.net/p/tei/bugs/664/" />.</item>

      <item>Several bibliographic entries for examples were added.</item>

      <item>The deprecated <att>form</att> attribute of the
      <gi>quotation</gi> element was removed.</item>

      <item>A more detailed explanation the difference between
      <att>datingMethod</att> and <att>calendar</att> was added per
      <ptr target="https://sourceforge.net/p/tei/bugs/668/" />.</item>

      <item>The <gi>constraintSpec</gi> element is now allowed inside
      <gi>specGrp</gi> per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/508/"
            />.</item>

      <item>The discussion of stand-off markup, in particular of the
      TEI XPointer schemes, has been expanded and improved.</item>

      <item><gi>msDesc</gi> now claims membership in <name
              type="class"
            >att.declaring</name> (and thus gets the
      <att>decls</att> attribute).</item>

      <item>Vestiges of the <q>mandatory when applicable</q> and
      <q>recommended when applicable</q> attribute usage statuses were
      removed per <ptr
              target="https://sourceforge.net/p/tei/bugs/676/"
            />.</item>


      <item>Schematron validation now confirms that multiple pointers
      appear in the <att>target</att> attribute on either
      <gi>join</gi> or <gi>link</gi>, and that only a single pointer
      appears in the <att>from</att> and <att>to</att> attributes of
      <gi>span</gi> per <ptr
              target="https://sourceforge.net/p/tei/bugs/671/"
            />.</item>


      <item>The escape to indicate a dollar sign in the value of
      <att>replacementPattern</att> was changed from <code>%24</code>
      to <code>$$</code> per <ptr
              target="https://sourceforge.net/p/tei/bugs/629/"
            />.</item>

      <item>The content model of <gi>summary</gi> was changed from
      <name type="macro">macro.phraseSeq</name> to <name
              type="macro"
            >macro.specialPara</name>, thus allowing children
      like <gi>cit</gi> and <gi>quote</gi> per <ptr
              target="https://sourceforge.net/p/tei/bugs/616/"
            />.</item>

      <item><gi>availability</gi> has been added to <name
              type="class"
            >model.biblPart</name> and directly to the content
      models of <gi>series</gi>, <gi>analytic</gi>, and
      <gi>monogr</gi> as per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/484/"
            />.</item>

      <item>The descriptions of <gi>biblScope</gi>, <gi>citedRange</gi> and <gi
            >locus</gi> now explain how to cite 
      single pages or ranges that only specify an initial location per
      <ptr
              target="https://sourceforge.net/p/tei/feature-requests/389/"
            />.</item>

      <item>The Guidelines no longer assert on the title page that
      they are published in Charlottesville, Virginia.</item>

      <item><gi>rs</gi> is now a member of <name
              type="class"
            >att.responsibility</name>, thus giving it the
      <att>cert</att> and <att>resp</att> attributes per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/509/"
            />.</item>

      <item>The <att>medium</att> attribute of <name
              type="class"
            >att.handFeatures</name> (and thus of the
      <gi>handNote</gi>, <gi>handShift</gi>, <gi>scriptNote</gi>, and
      <gi>typeNote</gi> elements) now permits multiple values from its
      enumerated list of values.</item>

      <item>The prose of the Guidelines and the element specification
      for <gi>list</gi> have been changed to differentiate between the
      <att>type</att> attribute, which should be used to identify the
      category of list, and the rendering attributes (<att>rend</att>,
      <att>style</att>, and <att>rendition</att>) which should be used
      to indicate how the list is rendered. Per <ptr
              target="https://sourceforge.net/p/tei/bugs/460/"
            />.</item>

	<item>The element specification for <gi>education</gi> was
	enhanced to show an example using the <att>from</att> and
	<att>to</att> attributes as well as the <att>notBefore</att>
	and <att>notAfter</att> attributes, to suggest more precise
	ways of indicating dates, if appropriate. Per <ptr
              target="https://sourceforge.net/p/tei/bugs/654/"
            />.</item>

        <item>The <att>new</att> attribute is now mandatory on the
        <gi>shift</gi> element as per <ptr
              target="https://sourceforge.net/p/tei/bugs/512/"
            />.</item>

        <item>The content model of <gi>geogFeat</gi> and
        <gi>offset</gi> is now <name
              type="macro"
            >macro.phraseSeq</name>, making them parallel to
        <gi>geogName</gi> per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/460/"
            />.</item>

	<item>The <gi>listRelation</gi> element and members of <name
              type="class"
            >model.headLike</name> are now permitted as
	children of <gi>listRelation</gi> per <ptr
              target="https://sourceforge.net/p/tei/bugs/658/"
            />.</item>

	<item>A new metadata element, <gi>punctuation</gi>, has been
	added to <name type="class">model.editorialDeclPart</name> for
	describing editorial practice with respect to punctuation
	marks.</item>

	<item>The <gi>surfaceGrp</gi> element was removed from <name
              type="class"
            >att.coordinated</name>, thus losing the
	<att>start</att>, <att>ulx</att>, <att>uly</att>,
	<att>lrx</att>, <att>lry</att>, and <att>points</att>
	attributes, per <ptr
              target="https://sourceforge.net/p/tei/bugs/679/"
            />.</item>

	<item>The discussion of the content of
	<gi>publicationStmt</gi> was altered to match the schema per
	<ptr target="https://sourceforge.net/p/tei/bugs/685/" />.</item>

	<item>And, of course, dozens of typos were corrected.</item>

      </list>
      </p>

      <p>In addition, improvements have been made to the XSL
      stylesheets (which provide processing of TEI ODD files for Roma
      and OxGarage as well as other TEI conversions). The Stylesheets
      are maintained separately from the Guidelines and are at <ref
          target="https://github.com/TEIC/Stylesheets"
        >https://github.com/TEIC/Stylesheets</ref>.</p>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!--
Copyright TEI Consortium.
Dual-licensed under CC-by and BSD2 licences
See the file COPYING.txt for details
$Date$
$Id$
-->
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
	<title>TEI P5 version 2.7.0 release notes</title>
      </titleStmt>
      <editionStmt>
	<edition>
	  <date when="2014-09-16">16 September 2014</date>
	</edition>
      </editionStmt>
      <publicationStmt>
	<authority>The Text Encoding Initiative</authority>
      </publicationStmt>
      <sourceDesc>
	<p>created retrospectively from svn Change-Log and SourceForge trackers</p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <p>This version of the TEI Guidelines introduces new features
      and resolves a number of issues raised by the TEI community. As
      always, the majority of these changes and corrections are a
      consequence of feature requests or bugs reported by the TEI
      community using the SourceForge tracking system. If you find
      something you think needs to change in the TEI Guidelines,
      schemas, tools, or website, please submit a feature request or
      bug ticket at <ref
          target="http://tei.sf.net/"
        >http://tei.sf.net/</ref> for consideration. Lists of <ref
          target="http://sourceforge.net/p/tei/bugs/search/?q=status%3Aclosed-wont-fix+or+status%3Aclosed-rejected+or+status%3Aclosed-out-of-date+or+status%3Aclosed-accepted+or+status%3Aclosed-works-for-me+or+status%3Aclosed+or+status%3Aclosed-duplicate+or+status%3Aclosed-invalid+or+status%3Aclosed-fixed"
        >closed bugs</ref> and <ref
          target="http://sourceforge.net/p/tei/feature-requests/search/?q=status%3Aclosed-wont-fix+or+status%3Aclosed-later+or+status%3Aclosed-rejected+or+status%3Aclosed-out-of-date+or+status%3Aclosed-accepted+or+status%3Aclosed-remind+or+status%3Aclosed+or+status%3Aclosed-duplicate+or+status%3Aclosed-invalid+or+status%3Aclosed-fixed"
        >closed feature requests</ref> are available on the site. </p>

      <p>Some of the more noticeable changes in <ref
          target="http://www.tei-c.org/Vault/P5/2.7.0/doc/tei-p5-doc/en/html/index.html"
        >this release</ref> include: <list>
      <!-- Add items below here in the form of: <item><gi>stage</gi>
           now claims membership of att.placement (and thus gets the
           <att>place</att> attribute) as per <ptr
           target="https://sourceforge.net/p/tei/feature-requests/476/"
           />.</item>
      -->
      <item>Chapter 5 has been expanded to include new recommendations
      and suggestions for handling text directionality and writing
      modes, including vertical text.</item>

      <item>Bibliography links in the Guidelines now appear in a pop-up
      box on the same page instead of jumping to the Bibliography page
      (if you have Javascript enabled in your browser).</item>

      <item>The <gi>resp</gi> element now claims membership in <name
              type="class"
            >att.datable</name> per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/513/"
            />.</item>

      <item>The use of <gi>altIdentifier</gi> as a direct child of
      <gi>msPart</gi> is now deprecated per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/294/"
            />:
      to be removed 2016-09-09.</item>

      <item>Dozens of links to external resources that have moved or
      disappeared have been fixed or replaced.</item>

      <item>Global elements were added to the content model of
      <gi>personGrp</gi> so that it matches more closely the permitted
      content of <gi>person</gi>, per <ptr
              target="https://sourceforge.net/p/tei/bugs/648/"
            />.</item>

      <item><q>e-mail</q> is now consistently spelled <q>email</q> per
      <ptr target="https://sourceforge.net/p/tei/bugs/664/" />.</item>

      <item>Several bibliographic entries for examples were added.</item>

      <item>The deprecated <att>form</att> attribute of the
      <gi>quotation</gi> element was removed.</item>

      <item>A more detailed explanation the difference between
      <att>datingMethod</att> and <att>calendar</att> was added per
      <ptr target="https://sourceforge.net/p/tei/bugs/668/" />.</item>

      <item>The <gi>constraintSpec</gi> element is now allowed inside
      <gi>specGrp</gi> per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/508/"
            />.</item>

      <item>The discussion of stand-off markup, in particular of the
      TEI XPointer schemes, has been expanded and improved.</item>

      <item><gi>msDesc</gi> now claims membership in <name
              type="class"
            >att.declaring</name> (and thus gets the
      <att>decls</att> attribute).</item>

      <item>Vestiges of the <q>mandatory when applicable</q> and
      <q>recommended when applicable</q> attribute usage statuses were
      removed per <ptr
              target="https://sourceforge.net/p/tei/bugs/676/"
            />.</item>


      <item>Schematron validation now confirms that multiple pointers
      appear in the <att>target</att> attribute on either
      <gi>join</gi> or <gi>link</gi>, and that only a single pointer
      appears in the <att>from</att> and <att>to</att> attributes of
      <gi>span</gi> per <ptr
              target="https://sourceforge.net/p/tei/bugs/671/"
            />.</item>


      <item>The escape to indicate a dollar sign in the value of
      <att>replacementPattern</att> was changed from <code>%24</code>
      to <code>$$</code> per <ptr
              target="https://sourceforge.net/p/tei/bugs/629/"
            />.</item>

      <item>The content model of <gi>summary</gi> was changed from
      <name type="macro">macro.phraseSeq</name> to <name
              type="macro"
            >macro.specialPara</name>, thus allowing children
      like <gi>cit</gi> and <gi>quote</gi> per <ptr
              target="https://sourceforge.net/p/tei/bugs/616/"
            />.</item>

      <item><gi>availability</gi> has been added to <name
              type="class"
            >model.biblPart</name> and directly to the content
      models of <gi>series</gi>, <gi>analytic</gi>, and
      <gi>monogr</gi> as per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/484/"
            />.</item>

      <item>The descriptions of <gi>biblScope</gi>, <gi>citedRange</gi> and <gi
            >locus</gi> now explain how to cite 
      single pages or ranges that only specify an initial location per
      <ptr
              target="https://sourceforge.net/p/tei/feature-requests/389/"
            />.</item>

      <item>The Guidelines no longer assert on the title page that
      they are published in Charlottesville, Virginia.</item>

      <item><gi>rs</gi> is now a member of <name
              type="class"
            >att.responsibility</name>, thus giving it the
      <att>cert</att> and <att>resp</att> attributes per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/509/"
            />.</item>

      <item>The <att>medium</att> attribute of <name
              type="class"
            >att.handFeatures</name> (and thus of the
      <gi>handNote</gi>, <gi>handShift</gi>, <gi>scriptNote</gi>, and
      <gi>typeNote</gi> elements) now permits multiple values from its
      enumerated list of values.</item>

      <item>The prose of the Guidelines and the element specification
      for <gi>list</gi> have been changed to differentiate between the
      <att>type</att> attribute, which should be used to identify the
      category of list, and the rendering attributes (<att>rend</att>,
      <att>style</att>, and <att>rendition</att>) which should be used
      to indicate how the list is rendered. Per <ptr
              target="https://sourceforge.net/p/tei/bugs/460/"
            />.</item>

	<item>The element specification for <gi>education</gi> was
	enhanced to show an example using the <att>from</att> and
	<att>to</att> attributes as well as the <att>notBefore</att>
	and <att>notAfter</att> attributes, to suggest more precise
	ways of indicating dates, if appropriate. Per <ptr
              target="https://sourceforge.net/p/tei/bugs/654/"
            />.</item>

        <item>The <att>new</att> attribute is now mandatory on the
        <gi>shift</gi> element as per <ptr
              target="https://sourceforge.net/p/tei/bugs/512/"
            />.</item>

        <item>The content model of <gi>geogFeat</gi> and
        <gi>offset</gi> is now <name
              type="macro"
            >macro.phraseSeq</name>, making them parallel to
        <gi>geogName</gi> per <ptr
              target="https://sourceforge.net/p/tei/feature-requests/460/"
            />.</item>

	<item>The <gi>listRelation</gi> element and members of <name
              type="class"
            >model.headLike</name> are now permitted as
	children of <gi>listRelation</gi> per <ptr
              target="https://sourceforge.net/p/tei/bugs/658/"
            />.</item>

	<item>A new metadata element, <gi>punctuation</gi>, has been
	added to <name type="class">model.editorialDeclPart</name> for
	describing editorial practice with respect to punctuation
	marks.</item>

	<item>The <gi>surfaceGrp</gi> element was removed from <name
              type="class"
            >att.coordinated</name>, thus losing the
	<att>start</att>, <att>ulx</att>, <att>uly</att>,
	<att>lrx</att>, <att>lry</att>, and <att>points</att>
	attributes, per <ptr target="https://sourceforge.net/p/tei/bugs/679/" />.</item>

	<item>The discussion of the content of
	<gi>publicationStmt</gi> was altered to match the schema per
	<ptr target="https://sourceforge.net/p/tei/bugs/685/" />.</item>

	<item>And, of course, dozens of typos were corrected.</item>

      </list>
      </p>

      <p>In addition, improvements have been made to the XSL
      stylesheets (which provide processing of TEI ODD files for Roma
      and OxGarage as well as other TEI conversions). The Stylesheets
      are maintained separately from the Guidelines and are at <ref
          target="https://github.com/TEIC/Stylesheets"
        >https://github.com/TEIC/Stylesheets</ref>.</p>
    </body>
  </text>
</TEI>

`````
