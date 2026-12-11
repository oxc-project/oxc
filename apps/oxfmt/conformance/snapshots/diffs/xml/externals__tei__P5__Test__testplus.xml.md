# externals/tei/P5/Test/testplus.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -547,9 +547,11 @@
 
       <div>
 	<head>A letter to No One</head>
 	<opener>
-	  <dateline>Northeastern U., <date when="2021-02-17">17 Feb 21</date></dateline>
+	  <dateline>Northeastern U., <date
+              when="2021-02-17"
+            >17 Feb 21</date></dateline>
 	  <salute>Dear Reader,</salute>
 	</opener>
 	<p>This letter exercises <gi>persPronouns</gi> a wee bit. It
 	should be valid in the signature block, below.</p>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<TEI
  xmlns:its="http://www.w3.org/2005/11/its"
  xmlns="http://www.tei-c.org/ns/1.0"
>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI All Plus Exercise file</title>
      </titleStmt>
      <publicationStmt>
        <p>Unpublished, as yet </p>
      </publicationStmt>
      <sourceDesc>
        <p>All my own invention </p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <div>
	<head>SVG</head>
      <p>And here is a picture:
  <figure><head>This is an SVG image</head><svg
              xmlns="http://www.w3.org/2000/svg"
              width="400"
              height="500"
            ><title
                xmlns="http://www.w3.org/2000/svg"
              >SGML/XML Processing Model</title><text
                xmlns="http://www.w3.org/2000/svg"
                x="30"
                y="100"
                style="font-family: sans-serif; font-size: 12pt;              stroke: none; fill: black;"
              >Document Instance (#PCDATA plus markup)</text><line
                x1="170"
                y1="101"
                x2="170"
                y2="175"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="100"
                y1="175"
                x2="240"
                y2="175"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="100"
                y1="173"
                x2="100"
                y2="250"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="240"
                y1="173"
                x2="240"
                y2="250"
                style="stroke-width: 5; stroke: black;"
              /><text
                xmlns="http://www.w3.org/2000/svg"
                x="80"
                y="265"
                style="font-family: sans-serif; font-size: 12pt;              stroke: none; fill: black;"
              >#PCDATA</text><text
                xmlns="http://www.w3.org/2000/svg"
                x="220"
                y="265"
                style="font-family: sans-serif; font-size: 12pt;               stroke: none; fill: black;"
              >Markup</text><line
                x1="240"
                y1="267"
                x2="240"
                y2="321"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="170"
                y1="321"
                x2="310"
                y2="321"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="170"
                y1="319"
                x2="170"
                y2="390"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="310"
                y1="319"
                x2="310"
                y2="390"
                style="stroke-width: 5; stroke: black;"
              /><text
                xmlns="http://www.w3.org/2000/svg"
                x="150"
                y="405"
                style="font-family: sans-serif; font-size: 12pt;               stroke: none; fill: black;"
              >Well-Formed</text><text
                xmlns="http://www.w3.org/2000/svg"
                x="290"
                y="405"
                style="font-family: sans-serif; font-size: 12pt;               stroke: none; fill: black;"
              >Valid</text></svg><include
              xmlns="http://www.w3.org/2001/XInclude"
              href="plan.svg"
            /></figure>
  </p>
      </div>
  <div>
    <head>Maths</head>
        <p
        >Due to the statistical nature of ionisation energy loss, large fluctuations can occur in
the amount of energy deposited by a particle traversing an absorber element.
Continuous processes such as multiple scattering and energy loss play a relevant role
in the longitudinal and lateral development of electromagnetic and hadronic
showers, and in the case of sampling calorimeters the measured resolution
can be significantly affected by such fluctuations in their active layers. The
description of ionisation fluctuations is characterised by the significance parameter
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula>,
which is proportional to the ratio of mean energy loss to the maximum
allowed energy transfer in a single collision with an atomic electron
<formula notation="MathML" rend="display"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mrow><mi>κ</mi><mo>=</mo><mfrac><mrow><mi>ξ</mi></mrow><mrow><msub
                    ><mi>E</mi><mrow><mtext
                        >max</mtext></mrow></msub></mrow></mfrac></mrow></math></formula>
               <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>E</mi><mrow><mtext
                  >max</mtext></mrow></msub></math></formula> is the
maximum transferable energy in a single collision with an atomic electron.
<formula notation="MathML" rend="display"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mrow><msub><mi>E</mi><mrow><mtext>max</mtext></mrow></msub><mo
                >=</mo><mfrac><mrow><mn>2</mn><msub><mi>m</mi><mrow><mi
                        >e</mi></mrow></msub><msup><mi>β</mi><mrow><mn
                        >2</mn></mrow></msup><msup><mi>γ</mi><mrow><mn
                        >2</mn></mrow></msup></mrow><mrow><mn>1</mn><mo
                    >+</mo><mn>2</mn><mi>γ</mi><msub><mi>m</mi><mrow><mi
                        >e</mi></mrow></msub><mo>/</mo><msub><mi>m</mi><mrow><mi
                        >x</mi></mrow></msub><mo>+</mo><msup><mfenced
                        open="("
                        close=")"
                      ><msub><mi>m</mi><mrow><mi>e</mi></mrow></msub><mo
                        >/</mo><msub><mi>m</mi><mrow><mi
                            >x</mi></mrow></msub></mfenced><mrow><mn
                        >2</mn></mrow></msup></mrow></mfrac><mo
                >,</mo></mrow></math></formula> where
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>γ</mi><mo>=</mo><mi>E</mi><mo>/</mo><msub><mi>m</mi><mrow><mi
                  >x</mi></mrow></msub></math></formula>,
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>E</mi></math></formula> is energy and
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>m</mi><mrow><mi
                  >x</mi></mrow></msub></math></formula> the mass of the
incident particle, <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msup><mi>β</mi><mrow><mn>2</mn></mrow></msup><mo>=</mo><mn
              >1</mn><mo>-</mo><mn>1</mn><mo>/</mo><msup><mi>γ</mi><mrow><mn
                  >2</mn></mrow></msup></math></formula>
and <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>m</mi><mrow><mi
                  >e</mi></mrow></msub></math></formula> is the
electron mass. <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi></math></formula>
comes from the Rutherford scattering crosss section and is defined as:
              <table rend="inline"><row role="data"><cell
                role="data"
                cols="1"
                rows="1"
              ><formula notation="MathML"><math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  ><mi>ξ</mi><mo>=</mo><mfrac><mrow><mn>2</mn><mi>π</mi><msup
                        ><mi>z</mi><mrow><mn>2</mn></mrow></msup><msup><mi
                          >e</mi><mrow><mn>4</mn></mrow></msup><msub><mi
                          >N</mi><mrow><mi>A</mi><mi>v</mi></mrow></msub><mi
                        >Z</mi><mi>ρ</mi><mi>δ</mi><mi>x</mi></mrow><mrow><msub
                        ><mi>m</mi><mrow><mi>e</mi></mrow></msub><msup><mi
                          >β</mi><mrow><mn>2</mn></mrow></msup><msup><mi
                          >c</mi><mrow><mn>2</mn></mrow></msup><mi
                        >A</mi></mrow></mfrac><mo>=</mo><mn>1</mn><mn>5</mn><mn
                    >3</mn><mo>.</mo><mn>4</mn><mfrac><mrow><msup><mi
                          >z</mi><mrow><mn>2</mn></mrow></msup></mrow><mrow
                      ><msup><mi>β</mi><mrow><mn
                            >2</mn></mrow></msup></mrow></mfrac><mfrac><mrow><mi
                        >Z</mi></mrow><mrow><mi>A</mi></mrow></mfrac><mi
                    >ρ</mi><mi>δ</mi><mi>x</mi><mspace width="12pt" /><mi
                    >keV </mi><mo>,</mo><mtext
                    /></math></formula></cell></row></table>
where
</p>
        <p>
          <table rend="inline">
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>z</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >charge of the incident particle </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <msub>
                      <mi>N</mi>
                      <mrow>
                        <mi>A</mi>
                        <mi>v</mi>
                      </mrow>
                    </msub>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >Avogadro's number               </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>Z</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >atomic number of the material</cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>A</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >atomic weight of the material </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>ρ</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >density                               </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>δ</mi>
                    <mi>x</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >thickness of the material        </cell>
            </row>
            <row role="data">
              <cell
                role="data"
                cols="1"
                rows="1"
              >                                                                  </cell>
            </row>
          </table>
        </p>
        <p><formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula>
measures the contribution of the collisions with energy transfer close to
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>E</mi><mrow><mtext
                  >max</mtext></mrow></msub></math></formula>. For a given absorber,
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula> tends towards large
values if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>δ</mi><mi>x</mi></math></formula> is large
and/or if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>β</mi></math></formula> is small.
Likewise, <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula> tends
towards zero if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>δ</mi><mi>x</mi></math></formula> is
small and/or if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>β</mi></math></formula>
approaches 1.
</p>
        <p>The value of <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula>
distinguishes two regimes which occur in the description of ionisation fluctuations
:
</p>
        <list rend="numbered">
          <item>
            <p>A
large
number
of
collisions
involving
the
loss
of
all
or
most
of
the
incident
particle
energy
during
the
traversal
of
an
absorber.
</p>
            <p>As
the
total
energy
transfer
is
composed
of
a
multitude
of
small
energy
losses,
we
can
apply
the
central
limit
theorem
and
describe
the
fluctuations
by
a
Gaussian
distribution.
This
case
is
applicable
to
non-relativistic
particles
and
is
described
by
the
inequality
<formula notation="MathML"><math
                  xmlns="http://www.w3.org/1998/Math/MathML"
                  overflow="scroll"
                ><mi>κ</mi><mo>&gt;</mo><mn>1</mn><mn>0</mn></math></formula>
(i.e.
when
the
mean
energy
loss
in
the
absorber
is
greater
than
the
maximum
energy
transfer
in
a
single
collision).
</p>
          </item>
          <item>
            <p>Particles
traversing
thin
counters
and
incident
electrons
under
any
conditions.
</p>
            <p>The
relevant
inequalities
and
distributions
are
<formula notation="MathML"><math
                  xmlns="http://www.w3.org/1998/Math/MathML"
                  overflow="scroll"
                ><mn>0</mn><mo>.</mo><mn>0</mn><mn>1</mn><mo>&lt;</mo><mi
                  >κ</mi><mo>&lt;</mo><mn>1</mn><mn
                  >0</mn></math></formula>, Vavilov distribution,
and
<formula notation="MathML"><math
                  xmlns="http://www.w3.org/1998/Math/MathML"
                  overflow="scroll"
                ><mi>κ</mi><mo>&lt;</mo><mn>0</mn><mo>.</mo><mn>0</mn><mn
                  >1</mn></math></formula>,
Landau
distribution.</p>
          </item>
        </list>
        <p>An additional regime is defined by the contribution of the collisions
with low energy transfer which can be estimated with the relation
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub></math></formula>,
where <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>I</mi><mrow><mn>0</mn></mrow></msub></math></formula>
is the mean ionisation potential of the atom. Landau theory assumes that
the number of these collisions is high, and consequently, it has a restriction
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub><mo>≫</mo><mn
              >1</mn></math></formula>. In <code>GEANT</code> (see
URL http://wwwinfo.cern.ch/asdoc/geant/geantall.html), the limit of Landau theory has
been set at <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub><mo>=</mo><mn>5</mn><mn
              >0</mn></math></formula>.
Below this limit special models taking into account the atomic structure of the material are
used. This is important in thin layers and gaseous materials. Figure <ptr
            target="#fg_phys332-1"
          /> shows the behaviour
of <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub></math></formula> as
a function of the layer thickness for an electron of 100 keV and 1 GeV of kinetic
energy in Argon, Silicon and Uranium.
</p>
      </div>

      <div>
        <head>ITS</head>
        <p>To be translated.</p>
        <p its:translate="no">not to be translated.</p>
      </div>

      <div>
	<head>A letter to No One</head>
	<opener>
	  <dateline>Northeastern U., <date
              when="2021-02-17"
            >17 Feb 21</date></dateline>
	  <salute>Dear Reader,</salute>
	</opener>
	<p>This letter exercises <gi>persPronouns</gi> a wee bit. It
	should be valid in the signature block, below.</p>
	<trailer>--Signed:</trailer>
	<closer>
	  <salute>Your humble servant,</salute>
	  <lb /><persName>Syd</persName>
	  <persPronouns
            evidence="selfIdentification"
            value="he"
          >(he/him/his)</persPronouns>
	</closer>
      </div>
	
      <div n="should_be_valid">
        <!-- no <stage> -->
        <sp>
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <p /><p />
        </sp>
        <sp>
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <p /><p />
        </sp>
        <!-- <stage> 1st -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
        </sp>
        <!-- <stage> 2nd -->
        <sp>
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <p /><p />
          <stage /><stage />
          <fw /><fw />
        </sp>
        <sp>
          <speaker />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <stage /><stage />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <stage /><stage />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
        </sp>
        <!-- <stage> 1st and before spoken -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <stage /><stage />
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
          <fw /><fw />
        </sp>
        <!-- <stage> 1st and mid-spoken -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <p /><p />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <p /><p />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <p /><p />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <!-- <stage> 1st and last -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <p /><p />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <p /><p />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <p /><p />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
        </sp>
      </div>
	
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<TEI
  xmlns:its="http://www.w3.org/2005/11/its"
  xmlns="http://www.tei-c.org/ns/1.0"
>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI All Plus Exercise file</title>
      </titleStmt>
      <publicationStmt>
        <p>Unpublished, as yet </p>
      </publicationStmt>
      <sourceDesc>
        <p>All my own invention </p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <div>
	<head>SVG</head>
      <p>And here is a picture:
  <figure><head>This is an SVG image</head><svg
              xmlns="http://www.w3.org/2000/svg"
              width="400"
              height="500"
            ><title
                xmlns="http://www.w3.org/2000/svg"
              >SGML/XML Processing Model</title><text
                xmlns="http://www.w3.org/2000/svg"
                x="30"
                y="100"
                style="font-family: sans-serif; font-size: 12pt;              stroke: none; fill: black;"
              >Document Instance (#PCDATA plus markup)</text><line
                x1="170"
                y1="101"
                x2="170"
                y2="175"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="100"
                y1="175"
                x2="240"
                y2="175"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="100"
                y1="173"
                x2="100"
                y2="250"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="240"
                y1="173"
                x2="240"
                y2="250"
                style="stroke-width: 5; stroke: black;"
              /><text
                xmlns="http://www.w3.org/2000/svg"
                x="80"
                y="265"
                style="font-family: sans-serif; font-size: 12pt;              stroke: none; fill: black;"
              >#PCDATA</text><text
                xmlns="http://www.w3.org/2000/svg"
                x="220"
                y="265"
                style="font-family: sans-serif; font-size: 12pt;               stroke: none; fill: black;"
              >Markup</text><line
                x1="240"
                y1="267"
                x2="240"
                y2="321"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="170"
                y1="321"
                x2="310"
                y2="321"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="170"
                y1="319"
                x2="170"
                y2="390"
                style="stroke-width: 5; stroke: black;"
              /><line
                x1="310"
                y1="319"
                x2="310"
                y2="390"
                style="stroke-width: 5; stroke: black;"
              /><text
                xmlns="http://www.w3.org/2000/svg"
                x="150"
                y="405"
                style="font-family: sans-serif; font-size: 12pt;               stroke: none; fill: black;"
              >Well-Formed</text><text
                xmlns="http://www.w3.org/2000/svg"
                x="290"
                y="405"
                style="font-family: sans-serif; font-size: 12pt;               stroke: none; fill: black;"
              >Valid</text></svg><include
              xmlns="http://www.w3.org/2001/XInclude"
              href="plan.svg"
            /></figure>
  </p>
      </div>
  <div>
    <head>Maths</head>
        <p
        >Due to the statistical nature of ionisation energy loss, large fluctuations can occur in
the amount of energy deposited by a particle traversing an absorber element.
Continuous processes such as multiple scattering and energy loss play a relevant role
in the longitudinal and lateral development of electromagnetic and hadronic
showers, and in the case of sampling calorimeters the measured resolution
can be significantly affected by such fluctuations in their active layers. The
description of ionisation fluctuations is characterised by the significance parameter
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula>,
which is proportional to the ratio of mean energy loss to the maximum
allowed energy transfer in a single collision with an atomic electron
<formula notation="MathML" rend="display"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mrow><mi>κ</mi><mo>=</mo><mfrac><mrow><mi>ξ</mi></mrow><mrow><msub
                    ><mi>E</mi><mrow><mtext
                        >max</mtext></mrow></msub></mrow></mfrac></mrow></math></formula>
               <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>E</mi><mrow><mtext
                  >max</mtext></mrow></msub></math></formula> is the
maximum transferable energy in a single collision with an atomic electron.
<formula notation="MathML" rend="display"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mrow><msub><mi>E</mi><mrow><mtext>max</mtext></mrow></msub><mo
                >=</mo><mfrac><mrow><mn>2</mn><msub><mi>m</mi><mrow><mi
                        >e</mi></mrow></msub><msup><mi>β</mi><mrow><mn
                        >2</mn></mrow></msup><msup><mi>γ</mi><mrow><mn
                        >2</mn></mrow></msup></mrow><mrow><mn>1</mn><mo
                    >+</mo><mn>2</mn><mi>γ</mi><msub><mi>m</mi><mrow><mi
                        >e</mi></mrow></msub><mo>/</mo><msub><mi>m</mi><mrow><mi
                        >x</mi></mrow></msub><mo>+</mo><msup><mfenced
                        open="("
                        close=")"
                      ><msub><mi>m</mi><mrow><mi>e</mi></mrow></msub><mo
                        >/</mo><msub><mi>m</mi><mrow><mi
                            >x</mi></mrow></msub></mfenced><mrow><mn
                        >2</mn></mrow></msup></mrow></mfrac><mo
                >,</mo></mrow></math></formula> where
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>γ</mi><mo>=</mo><mi>E</mi><mo>/</mo><msub><mi>m</mi><mrow><mi
                  >x</mi></mrow></msub></math></formula>,
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>E</mi></math></formula> is energy and
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>m</mi><mrow><mi
                  >x</mi></mrow></msub></math></formula> the mass of the
incident particle, <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msup><mi>β</mi><mrow><mn>2</mn></mrow></msup><mo>=</mo><mn
              >1</mn><mo>-</mo><mn>1</mn><mo>/</mo><msup><mi>γ</mi><mrow><mn
                  >2</mn></mrow></msup></math></formula>
and <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>m</mi><mrow><mi
                  >e</mi></mrow></msub></math></formula> is the
electron mass. <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi></math></formula>
comes from the Rutherford scattering crosss section and is defined as:
              <table rend="inline"><row role="data"><cell
                role="data"
                cols="1"
                rows="1"
              ><formula notation="MathML"><math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  ><mi>ξ</mi><mo>=</mo><mfrac><mrow><mn>2</mn><mi>π</mi><msup
                        ><mi>z</mi><mrow><mn>2</mn></mrow></msup><msup><mi
                          >e</mi><mrow><mn>4</mn></mrow></msup><msub><mi
                          >N</mi><mrow><mi>A</mi><mi>v</mi></mrow></msub><mi
                        >Z</mi><mi>ρ</mi><mi>δ</mi><mi>x</mi></mrow><mrow><msub
                        ><mi>m</mi><mrow><mi>e</mi></mrow></msub><msup><mi
                          >β</mi><mrow><mn>2</mn></mrow></msup><msup><mi
                          >c</mi><mrow><mn>2</mn></mrow></msup><mi
                        >A</mi></mrow></mfrac><mo>=</mo><mn>1</mn><mn>5</mn><mn
                    >3</mn><mo>.</mo><mn>4</mn><mfrac><mrow><msup><mi
                          >z</mi><mrow><mn>2</mn></mrow></msup></mrow><mrow
                      ><msup><mi>β</mi><mrow><mn
                            >2</mn></mrow></msup></mrow></mfrac><mfrac><mrow><mi
                        >Z</mi></mrow><mrow><mi>A</mi></mrow></mfrac><mi
                    >ρ</mi><mi>δ</mi><mi>x</mi><mspace width="12pt" /><mi
                    >keV </mi><mo>,</mo><mtext
                    /></math></formula></cell></row></table>
where
</p>
        <p>
          <table rend="inline">
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>z</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >charge of the incident particle </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <msub>
                      <mi>N</mi>
                      <mrow>
                        <mi>A</mi>
                        <mi>v</mi>
                      </mrow>
                    </msub>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >Avogadro's number               </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>Z</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >atomic number of the material</cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>A</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >atomic weight of the material </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>ρ</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >density                               </cell>
            </row>
            <row role="data">
              <cell role="data" cols="1" rows="1">
                <formula notation="MathML">
                  <math
                    xmlns="http://www.w3.org/1998/Math/MathML"
                    overflow="scroll"
                  >
                    <mi>δ</mi>
                    <mi>x</mi>
                  </math>
                </formula>
              </cell>
              <cell
                role="data"
                cols="1"
                rows="1"
              >thickness of the material        </cell>
            </row>
            <row role="data">
              <cell
                role="data"
                cols="1"
                rows="1"
              >                                                                  </cell>
            </row>
          </table>
        </p>
        <p><formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula>
measures the contribution of the collisions with energy transfer close to
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>E</mi><mrow><mtext
                  >max</mtext></mrow></msub></math></formula>. For a given absorber,
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula> tends towards large
values if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>δ</mi><mi>x</mi></math></formula> is large
and/or if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>β</mi></math></formula> is small.
Likewise, <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula> tends
towards zero if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>δ</mi><mi>x</mi></math></formula> is
small and/or if <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>β</mi></math></formula>
approaches 1.
</p>
        <p>The value of <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>κ</mi></math></formula>
distinguishes two regimes which occur in the description of ionisation fluctuations
:
</p>
        <list rend="numbered">
          <item>
            <p>A
large
number
of
collisions
involving
the
loss
of
all
or
most
of
the
incident
particle
energy
during
the
traversal
of
an
absorber.
</p>
            <p>As
the
total
energy
transfer
is
composed
of
a
multitude
of
small
energy
losses,
we
can
apply
the
central
limit
theorem
and
describe
the
fluctuations
by
a
Gaussian
distribution.
This
case
is
applicable
to
non-relativistic
particles
and
is
described
by
the
inequality
<formula notation="MathML"><math
                  xmlns="http://www.w3.org/1998/Math/MathML"
                  overflow="scroll"
                ><mi>κ</mi><mo>&gt;</mo><mn>1</mn><mn>0</mn></math></formula>
(i.e.
when
the
mean
energy
loss
in
the
absorber
is
greater
than
the
maximum
energy
transfer
in
a
single
collision).
</p>
          </item>
          <item>
            <p>Particles
traversing
thin
counters
and
incident
electrons
under
any
conditions.
</p>
            <p>The
relevant
inequalities
and
distributions
are
<formula notation="MathML"><math
                  xmlns="http://www.w3.org/1998/Math/MathML"
                  overflow="scroll"
                ><mn>0</mn><mo>.</mo><mn>0</mn><mn>1</mn><mo>&lt;</mo><mi
                  >κ</mi><mo>&lt;</mo><mn>1</mn><mn
                  >0</mn></math></formula>, Vavilov distribution,
and
<formula notation="MathML"><math
                  xmlns="http://www.w3.org/1998/Math/MathML"
                  overflow="scroll"
                ><mi>κ</mi><mo>&lt;</mo><mn>0</mn><mo>.</mo><mn>0</mn><mn
                  >1</mn></math></formula>,
Landau
distribution.</p>
          </item>
        </list>
        <p>An additional regime is defined by the contribution of the collisions
with low energy transfer which can be estimated with the relation
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub></math></formula>,
where <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><msub><mi>I</mi><mrow><mn>0</mn></mrow></msub></math></formula>
is the mean ionisation potential of the atom. Landau theory assumes that
the number of these collisions is high, and consequently, it has a restriction
<formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub><mo>≫</mo><mn
              >1</mn></math></formula>. In <code>GEANT</code> (see
URL http://wwwinfo.cern.ch/asdoc/geant/geantall.html), the limit of Landau theory has
been set at <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub><mo>=</mo><mn>5</mn><mn
              >0</mn></math></formula>.
Below this limit special models taking into account the atomic structure of the material are
used. This is important in thin layers and gaseous materials. Figure <ptr
            target="#fg_phys332-1"
          /> shows the behaviour
of <formula notation="MathML"><math
              xmlns="http://www.w3.org/1998/Math/MathML"
              overflow="scroll"
            ><mi>ξ</mi><mo>/</mo><msub><mi>I</mi><mrow><mn
                  >0</mn></mrow></msub></math></formula> as
a function of the layer thickness for an electron of 100 keV and 1 GeV of kinetic
energy in Argon, Silicon and Uranium.
</p>
      </div>

      <div>
        <head>ITS</head>
        <p>To be translated.</p>
        <p its:translate="no">not to be translated.</p>
      </div>

      <div>
	<head>A letter to No One</head>
	<opener>
	  <dateline>Northeastern U., <date when="2021-02-17">17 Feb 21</date></dateline>
	  <salute>Dear Reader,</salute>
	</opener>
	<p>This letter exercises <gi>persPronouns</gi> a wee bit. It
	should be valid in the signature block, below.</p>
	<trailer>--Signed:</trailer>
	<closer>
	  <salute>Your humble servant,</salute>
	  <lb /><persName>Syd</persName>
	  <persPronouns
            evidence="selfIdentification"
            value="he"
          >(he/him/his)</persPronouns>
	</closer>
      </div>
	
      <div n="should_be_valid">
        <!-- no <stage> -->
        <sp>
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <p /><p />
        </sp>
        <sp>
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <p /><p />
        </sp>
        <!-- <stage> 1st -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
        </sp>
        <!-- <stage> 2nd -->
        <sp>
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <p /><p />
          <stage /><stage />
          <fw /><fw />
        </sp>
        <sp>
          <speaker />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <stage /><stage />
          <speaker />
          <p /><p />
        </sp>
        <sp>
          <fw /><fw />
          <stage /><stage />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
        </sp>
        <!-- <stage> 1st and before spoken -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <stage /><stage />
          <p /><p />
          <fw /><fw />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
          <fw /><fw />
        </sp>
        <!-- <stage> 1st and mid-spoken -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <p /><p />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <p /><p />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <p /><p />
          <stage /><stage />
          <p /><p />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
          <p /><p />
        </sp>
        <!-- <stage> 1st and last -->
        <sp>
          <stage /><stage />
          <fw /><fw />
          <p /><p />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <speaker />
          <p /><p />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <p /><p />
          <stage /><stage />
        </sp>
        <sp>
          <stage /><stage />
          <fw /><fw />
          <speaker />
          <fw /><fw />
          <p /><p />
          <fw /><fw />
          <stage /><stage />
        </sp>
      </div>
	
    </body>
  </text>
</TEI>

`````
