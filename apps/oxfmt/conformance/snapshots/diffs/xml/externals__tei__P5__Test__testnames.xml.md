# externals/tei/P5/Test/testnames.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -446,9 +446,12 @@
 	    <birth
               notBefore="1681-09-28"
               notAfter="1681-09-28"
             >28 September 1681</birth>
-	    <death notBefore="1762-11-01" notAfter="1762-11-01">1 November 1762</death>
+	    <death
+              notBefore="1762-11-01"
+              notAfter="1762-11-01"
+            >1 November 1762</death>
 	    <residence>
 	      <placeName>
 		<settlement type="farm">Hlíðarendi</settlement>
 		<region type="parish">Fljótshlíðarhreppur</region>
@@ -546,10 +549,14 @@
                   type="geog"
                 >Zealand</region><country
                   key="DK"
                 >Denmark</country></placeName></birth>
-	    <death notBefore="1745-04-25" notAfter="1745-04-25">25 April 1745 <placeName
-              ><settlement type="manor">Krogerup</settlement><region
+	    <death
+              notBefore="1745-04-25"
+              notAfter="1745-04-25"
+            >25 April 1745 <placeName><settlement
+                  type="manor"
+                >Krogerup</settlement><region
                   type="geog"
                 >Zealand</region><country
                   key="DK"
                 >Denmark</country></placeName></death>
@@ -606,9 +613,12 @@
 	  </person>
 	  <person xml:id="GudJon08" sex="1" role="undetermined">
 	    <persName xml:lang="is">Guðmundur Jónsson</persName>
 	    <persName xml:lang="is">Guðmundur Skagfjörð</persName>
-	    <birth notBefore="1758-10-28" notAfter="1758-10-28">28 October 1758</birth>
+	    <birth
+              notBefore="1758-10-28"
+              notAfter="1758-10-28"
+            >28 October 1758</birth>
 	    <death
               notBefore="1844-09-17"
               notAfter="1844-09-17"
             >17 September 1844</death>
@@ -625,9 +635,12 @@
 	  </person>
 	  <person xml:id="GudSte03" sex="2" role="owner">
 	    <persName xml:lang="is">Guðríður Stefánsdóttir</persName>
 	    <birth notBefore="1639" notAfter="1639">1639</birth>
-	    <death notBefore="1728-02-14" notAfter="1728-02-14">14 February 1728</death>
+	    <death
+              notBefore="1728-02-14"
+              notAfter="1728-02-14"
+            >14 February 1728</death>
 	    <residence>
 	      <placeName>
 		<settlement type="farm">Húsafell</settlement>
 		<region type="county">Borgarfjarðarsýsla</region>
@@ -656,9 +669,12 @@
 	  </person>
 	  <person xml:id="GudVig01" sex="1" role="scholar">
 	    <persName xml:lang="is">Guðbrandur Vigfússon</persName>
 	    <birth notBefore="1827-03-13" notAfter="1827-03-13">13 March 1827</birth>
-	    <death notBefore="1899-01-31" notAfter="1899-01-31">31 January 1899</death>
+	    <death
+              notBefore="1899-01-31"
+              notAfter="1899-01-31"
+            >31 January 1899</death>
 	    <residence>
 	      <placeName>
 		<settlement type="city">Oxford</settlement>
 		<country key="UK">United Kingdom</country>
@@ -737,10 +753,16 @@
 	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 305-306</bibl>
 	  </person>
 	  <person xml:id="HanHal01" sex="1" role="owner">
 	    <persName xml:lang="is">Hannes Halldórsson</persName>
-	    <birth notBefore="1668-02-04" notAfter="1668-02-04">4 February 1668</birth>
-	    <death notBefore="1731-11-30" notAfter="1731-11-30">30 November 1731</death>
+	    <birth
+              notBefore="1668-02-04"
+              notAfter="1668-02-04"
+            >4 February 1668</birth>
+	    <death
+              notBefore="1731-11-30"
+              notAfter="1731-11-30"
+            >30 November 1731</death>
 	    <residence>
 	      <placeName>
 		<settlement type="farm">Reykholt</settlement>
 		<region type="county">Borgarfjarðarsýsla</region>
@@ -864,9 +886,12 @@
               >lensmand</foreign> of Bratsberg</occupation>
 	  </person>
 	  <person xml:id="JenRos01" sex="1" role="owner">
 	    <persName xml:lang="da">Jens Rosenkrantz</persName>
-	    <birth notBefore="1640-12-28" notAfter="1640-12-28">18 December 1640</birth>
+	    <birth
+              notBefore="1640-12-28"
+              notAfter="1640-12-28"
+            >18 December 1640</birth>
 	    <death
               notBefore="1695-01-13"
               notAfter="1695-01-13"
             >13 January 1695 <placeName><settlement
@@ -1008,9 +1033,12 @@
 	  <person xml:id="JonSte01" sex="1" role="owner">
 	    <persName xml:lang="is">Jón Steindórsson</persName>
 	    <persName xml:lang="is">Jón Steinþórsson</persName>
 	    <birth notBefore="1609" notAfter="1609">1609</birth>
-	    <death notBefore="1672-02-18" notAfter="1672-02-18">18 February 1672</death>
+	    <death
+              notBefore="1672-02-18"
+              notAfter="1672-02-18"
+            >18 February 1672</death>
 	    <residence>
 	      <placeName>
 		<settlement type="farm">Knörr</settlement>
 		<region type="county">Snæfellsnessýsla</region>
@@ -1083,9 +1111,12 @@
 	  </person>
 	  <person xml:id="MagAra01" sex="1" role="owner">
 	    <persName xml:lang="is">Magnús Arason</persName>
 	    <birth notBefore="1684" notAfter="1684">1684</birth>
-	    <death notBefore="1728-01-19" notAfter="1728-01-19">19 January 1728</death>
+	    <death
+              notBefore="1728-01-19"
+              notAfter="1728-01-19"
+            >19 January 1728</death>
 	    <residence>
 	      <placeName>
 		<country key="IS">Iceland</country>
 	      </placeName>
@@ -1101,9 +1132,12 @@
 	  </person>
 	  <person xml:id="MagBjo03" sex="1" role="owner">
 	    <persName xml:lang="is">Magnús Björnsson</persName>
 	    <birth notBefore="1595" notAfter="1595">1595</birth>
-	    <death notBefore="1662-12-06" notAfter="1662-12-06">6 December 1662</death>
+	    <death
+              notBefore="1662-12-06"
+              notAfter="1662-12-06"
+            >6 December 1662</death>
 	    <residence>
 	      <placeName>
 		<settlement type="farm">Munkaþverárklaustur</settlement>
 		<region type="county">Eyjafjarðarsýsla</region>
@@ -1183,9 +1217,12 @@
 	    <occupation>Book conservator</occupation>
 	  </person>
 	  <person xml:id="MarOve01" sex="2" role="scholar">
 	    <persName xml:lang="da">Mariane Overgaard</persName>
-	    <birth notBefore="1941-12-14" notAfter="1941-12-14">17 December 1941</birth>
+	    <birth
+              notBefore="1941-12-14"
+              notAfter="1941-12-14"
+            >17 December 1941</birth>
 	    <residence>
 	      <placeName>
 		<settlement type="city">Copenhagen</settlement>
 		<country key="DK">Denmark</country>
@@ -1346,9 +1383,12 @@
 	    </occupation>
 	  </person>
 	  <person xml:id="PedLaa01" sex="1" role="scholar">
 	    <persName xml:lang="da">Peder Laale</persName>
-	    <birth notBefore="1300" notAfter="1350">1300-tallets første halvdel</birth>
+	    <birth
+              notBefore="1300"
+              notAfter="1350"
+            >1300-tallets første halvdel</birth>
 	    <death notBefore="1350" notAfter="1400">1300-tallets anden halvdel</death>
 	  </person>
 	  <person xml:id="PerRaev01" sex="1" role="poet">
 	    <persName xml:lang="da">Ræv Lille, Per</persName>
@@ -1375,10 +1415,16 @@
 	    </residence>
 	  </person>
 	  <person xml:id="SigBjo01" sex="1" role="owner">
 	    <persName xml:lang="is">Sigurður Björnsson</persName>
-	    <birth notBefore="1643-02-01" notAfter="1643-02-01">1 February 1643</birth>
-	    <death notBefore="1723-09-03" notAfter="1723-09-03">3 September 1723</death>
+	    <birth
+              notBefore="1643-02-01"
+              notAfter="1643-02-01"
+            >1 February 1643</birth>
+	    <death
+              notBefore="1723-09-03"
+              notAfter="1723-09-03"
+            >3 September 1723</death>
 	    <residence>
 	      <placeName>
 		<settlement type="farm">Saurbær</settlement>
 		<region type="county">Kjósarsýsla</region>
@@ -1433,25 +1479,35 @@
 	  </person>
 	  <person xml:id="SteJon03" sex="1" role="owner">
 	    <persName xml:lang="is">Steinn Jónsson</persName>
 	    <birth notBefore="1660-08-30" notAfter="1660-08-30">30 August 1660</birth>
-	    <death notBefore="1739-12-03" notAfter="1739-12-03">3 December 1739</death>
+	    <death
+              notBefore="1739-12-03"
+              notAfter="1739-12-03"
+            >3 December 1739</death>
 	    <occupation>Bishop</occupation>
 	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, pp. 351-52</bibl>
 	  </person>
 	  <person xml:id="SteKar01" sex="1" role="scholar">
 	    <persName xml:lang="is">Stefán Karlsson</persName>
-	    <birth notBefore="1928-12-02" notAfter="1928-12-02">2 December 1928</birth>
+	    <birth
+              notBefore="1928-12-02"
+              notAfter="1928-12-02"
+            >2 December 1928</birth>
 	    <occupation>Scholar</occupation>
 	  </person>
 	  <person
             xml:id="ThoBar01"
             sex="1"
             role="owner loaner correspondent official annotator"
           >
 	    <persName xml:lang="da">Thomas Bartholin</persName>
-	    <birth notBefore="1659-03-29" notAfter="1659-03-29">29 March 1659 <placeName
-              ><settlement type="city">Roskilde</settlement><country
+	    <birth
+              notBefore="1659-03-29"
+              notAfter="1659-03-29"
+            >29 March 1659 <placeName><settlement
+                  type="city"
+                >Roskilde</settlement><country
                   key="DK"
                 >Denmark</country></placeName></birth>
 	    <death
               notBefore="1690-11-05"
@@ -1483,9 +1539,12 @@
 	    </occupation>
 	  </person>
 	  <person xml:id="ThorHel01" sex="1" role="scholar">
 	    <persName xml:lang="is">Þorsteinn Helgason</persName>
-	    <birth notBefore="1806-02-12" notAfter="1806-02-12">12 February 1806</birth>
+	    <birth
+              notBefore="1806-02-12"
+              notAfter="1806-02-12"
+            >12 February 1806</birth>
 	    <death notBefore="1839-03-07" notAfter="1839-03-07">7 March 1839</death>
 	    <occupation>Priest</occupation>
 	  </person>
 	  <person xml:id="ThorIll01" sex="1" role="undetermined">
@@ -1496,9 +1555,12 @@
 	  </person>
 	  <person xml:id="ThorJon06" sex="1" role="owner">
 	    <persName xml:lang="is">Þórður Jónsson</persName>
 	    <birth notBefore="1599" notAfter="1619">c. 1609</birth>
-	    <death notBefore="1670-10-27" notAfter="1670-10-27">27 October 1670</death>
+	    <death
+              notBefore="1670-10-27"
+              notAfter="1670-10-27"
+            >27 October 1670</death>
 	    <occupation>Priest</occupation>
 	  </person>
 	  <person xml:id="ThorJon07" sex="1" role="owner">
 	    <persName xml:lang="is">Þórður Jónsson</persName>
@@ -1544,9 +1606,11 @@
 		<region type="compass">Western</region>
 		<country key="IS">Iceland</country>
 	      </placeName>
 	    </residence>
-	    <bibl><ref target="IsArt">Íslenzkar ártíðarskrár</ref>, pp. 196, 208</bibl>
+	    <bibl><ref
+                target="IsArt"
+              >Íslenzkar ártíðarskrár</ref>, pp. 196, 208</bibl>
 	  </person>
 	  <person xml:id="ThorSte02" sex="1" role="owner">
 	    <persName xml:lang="is">Þorvaldur Stefánsson</persName>
 	    <birth notBefore="1666" notAfter="1666">1666</birth>
@@ -1590,9 +1654,12 @@
 	  </person>
 	  <person xml:id="ThorThor09" sex="1" role="owner">
 	    <persName xml:lang="is">Þorlákur Þórðarson</persName>
 	    <birth notBefore="1675-05-02" notAfter="1675-05-02">2 May 1675</birth>
-	    <death notBefore="1697-11-04" notAfter="1697-11-04">4 November 1697</death>
+	    <death
+              notBefore="1697-11-04"
+              notAfter="1697-11-04"
+            >4 November 1697</death>
 	    <occupation>Rektor</occupation>
 	  </person>
 	  <person xml:id="ThorTor01" sex="1" role="owner scholar reporter marginal">
 	    <persName xml:lang="is">Þormóður Torfason</persName>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<?oxygen RNGSchema="testnames.rnc" type="compact"?>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
	<title>The title</title>
      </titleStmt>
      <editionStmt>
	<p />
      </editionStmt>
      <publicationStmt>
	<p />
      </publicationStmt>
      <sourceDesc>
	<listNym n="greeks">
	  <nym xml:id="Suros">
	    <form xml:lang="el-grc">Σύρος</form>
	    <form xml:lang="el-grc-x-lgpnno">Suros</form>
	    <form xml:lang="el-grc-x-lgpn">Su1ros</form>
	    <form xml:lang="el-grc-x-perseus">*su/ros</form>
	  </nym>
	  <nym xml:id="Qemistoklhs">
	    <form xml:lang="el-grc">Θεμιστοκλῆς</form>
	    <form xml:lang="el-grc-x-lgpnno">Qemistoklhs</form>
	    <form xml:lang="el-grc-x-lgpn">Qemistoklh3s</form>
	    <form xml:lang="el-grc-x-perseus">*qemistoklh=s</form>
	  </nym>
	  <nym xml:id="Lampwn">
	    <form xml:lang="el-grc">Λάμπων</form>
	    <form xml:lang="el-grc-x-lgpnno">Lampwn</form>
	    <form xml:lang="el-grc-x-lgpn">La1mpwn</form>
	    <form xml:lang="el-grc-x-perseus">*la/mpwn</form>
	  </nym>
	  <nym xml:id="Qeodekths">
	    <form xml:lang="el-grc">Θεοδέκτης</form>
	    <form xml:lang="el-grc-x-lgpnno">Qeodekths</form>
	    <form xml:lang="el-grc-x-lgpn">Qeode1kths</form>
	    <form xml:lang="el-grc-x-perseus">*qeode/kths</form>
	  </nym>
	  <nym xml:id="Strouqwn">
	    <form xml:lang="el-grc">Στρούθων</form>
	    <form xml:lang="el-grc-x-lgpnno">Strouqwn</form>
	    <form xml:lang="el-grc-x-lgpn">Strou1qwn</form>
	    <form xml:lang="el-grc-x-perseus">*strou/qwn</form>
	  </nym>
	  <nym xml:id="Gnaqwnidhs">
	    <form xml:lang="el-grc">Γναθωνίδης</form>
         <form xml:lang="el-grc-x-lgpnno">Gnaqwnidhs</form>
	 <form xml:lang="el-grc-x-lgpn">Gnaqwni1dhs</form>
	 <form xml:lang="el-grc-x-perseus">*gnaqwni/dhs</form>
	  </nym>
	  <nym xml:id="Nigrinos">
         <form xml:lang="el-grc">Νιγρῖνος</form>
	 <form xml:lang="el-grc-x-lgpnno">Nigrinos</form>
	 <form xml:lang="el-grc-x-lgpn">Nigri3nos</form>
	 <form xml:lang="el-grc-x-perseus">*nigri=nos</form>
	  </nym>
	  <nym xml:id="Swsis">
	    <form xml:lang="el-grc">Σωσίς</form>
	    <form xml:lang="el-grc-x-lgpnno">Swsis</form>
	    <form xml:lang="el-grc-x-lgpn">Swsi1s</form>
	    <form xml:lang="el-grc-x-perseus">*swsi/s</form>
	  </nym>
	  <nym xml:id="Ermos">
	    <form xml:lang="el-grc">῞Ερμος</form>
	    <form xml:lang="el-grc-x-lgpnno">Ermos</form>
	    <form xml:lang="el-grc-x-lgpn">*E1rmos</form>
	    <form xml:lang="el-grc-x-perseus">*(/ermos</form>
	  </nym>
	  <nym xml:id="Nemeias">
	    <form xml:lang="el-grc">Νεμειάς</form>
	    <form xml:lang="el-grc-x-lgpnno">Nemeias</form>
	    <form xml:lang="el-grc-x-lgpn">Nemeia1s</form>
	    <form xml:lang="el-grc-x-perseus">*nemeia/s</form>
	  </nym>
	  <nym xml:id="Filokraths">
	    <form xml:lang="el-grc">Φιλοκράτης</form>
	    <form xml:lang="el-grc-x-lgpnno">Filokraths</form>
	    <form xml:lang="el-grc-x-lgpn">Filokra1ths</form>
	    <form xml:lang="el-grc-x-perseus">*filokra/ths</form>
	  </nym>
	</listNym>
	<listPerson n="Icelanders">
	  <person xml:id="AndVed01" sex="1" role="owner">
	    <persName xml:lang="da">Anders Sørensen Vedel</persName>
	    <birth when="1542-11-09">9 November 1542 <placeName><settlement
                  type="city"
                >Vejle</settlement><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death when="1616-02-13">13 February 1616 <placeName><settlement
                  type="city"
                >Ribe</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <occupation>Historian</occupation>
	    <bibl><ref
                target="DBL"
              >Dansk biografisk Leksikon</ref> XXV, pp. 183-92</bibl>
	  </person>
	  <person xml:id="AnkKys01" sex="1" role="binder" rend="nolist">
	    <persName xml:lang="da">Anker Kyster</persName>
	    <birth when="1864">1864</birth>
	    <death when="1939">1939</death>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book binder</occupation>
	  </person>
	  <person xml:id="AnnHan01" sex="2" role="cataloguer" rend="nolist">
	    <persName xml:lang="da">Anne Mette Hansen</persName>
	    <birth when="1959-09-30">30 September 1959</birth>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="AprBej01" sex="1" role="author">
	    <persName xml:lang="pl">Apringius de Beja</persName>
	    <persName xml:lang="la">Apringius Pacensis</persName>
	    <birth notBefore="0500" notAfter="0550">c. 525</birth>
	    <death notBefore="0550" notAfter="0600">c. 575</death>
	    <residence>
	      <placeName>
		<settlement type="city">Beja</settlement>
		<country>Portugal</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	  </person>
	  <person xml:id="ArnGis02" sex="1" role="owner">
	    <persName xml:lang="is">Árni Gíslason</persName>
	    <residence>
	      <placeName>
		<settlement type="farm">Galtardalstunga</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="ArnHak01" sex="1" role="owner">
	    <persName xml:lang="is">Árni Hákonarson</persName>
	    <birth when="1516">1516</birth>
	    <death when="1571">1571</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Lundur</settlement>
		<region type="geog">Lundarreykjadalur</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 91</bibl>
	  </person>
	  <person xml:id="ArnJon01" sex="1" role="scholar">
	    <persName xml:lang="is">Arngrímur Jónsson Vídalín</persName>
	    <persName xml:lang="la">Arngrimus Jonas</persName>
	    <birth notBefore="1568" notAfter="1568">1568</birth>
	    <death when="1648-06-27">27 June 1648</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Melur</settlement>
		<region type="geog">Miðfjörður</region>
		<region type="compass">Northern </region>
		<region type="county">Húnavatnssýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest, <foreign
                xml:lang="la"
              >Rector Officialis</foreign></occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 29-31</bibl>
	  </person>
	  <person xml:id="ArnMag01" sex="1" role="scholar">
	    <persName xml:lang="is">Árni Magnússon</persName>
	    <persName xml:lang="la">Arnas Magnæus</persName>
	    <persName xml:lang="da">Arne Magnusson</persName>
	    <birth when="1663-11-13">13 November 1663</birth>
	    <death when="1730-01-07">7 January 1730</death>
	    <residence>
	      <date from="1663" to="1680">1663-1680</date>
	      <placeName>
		<settlement type="farm">Hvammur</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1680" to="1683">1680-1683</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1683" to="1685">1683-1685</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1685" to="1686">1685-1686</date>
	      <placeName>
		<settlement type="farm">Hvammur</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1686" to="1689">1686-1689</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1689" to="1690">1689-1690</date>
	      <placeName>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1690" to="1694">1690-1694</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1694" to="1696">1694-1696</date>
	      <placeName>
		<country key="D">Germany</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1696" to="1702">1696-1702</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1702" to="1705">1702-1705</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1705" to="1706">1705-1706</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1706" to="1708">1706-1708</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1708" to="1709">1708-1709</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1709" to="1712">1709-1712</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1712" to="1730">1712-1730</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor, <foreign
                xml:lang="da"
              >Arkivsekretær</foreign> (Secretary of the Royal Archives)</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 62-63</bibl>
	    <bibl><ref
                target="DBL"
              >Dansk Biografisk Leksikon</ref> XV, pp. 230-34</bibl>
	  </person>
	  <person xml:id="AsgJon01" sex="1" role="scribe">
	    <persName xml:lang="is">Ásgeir Jónsson</persName>
	    <birth when="1657">1657</birth>
	    <death when="1707-08-27">27 July 1707</death>
	    <residence>
	      <date from="1657" to="1686">1657-1868</date>
	      <placeName>
		<settlement type="farm">Hjalli</settlement>
		<region type="geog">Ölfus</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1686" to="1688">1686-1688</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1688" to="1705">1688-1707</date>
	      <placeName>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <occupation>Scribe</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 91-92</bibl>
	  </person>
	  <person xml:id="AudBen01" sex="1" role="owner">
	    <persName xml:lang="is">Auðun Benediktsson</persName>
	    <birth when="1675">1675</birth>
	    <death when="1707">1707</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Borg á Mýrum</settlement>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 106-107</bibl>
	  </person>
	  <person xml:id="BenMon01" sex="1" role="owner">
	    <persName xml:lang="es">Benito Arias Montano</persName>
	    <birth notBefore="1527" notAfter="1527">1527</birth>
	    <death notBefore="1598" notAfter="1598">1598</death>
	    <residence>
	      <placeName>
		<country key="ES">Spain</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="BirDal01" sex="2" role="binder" rend="nolist">
	    <persName xml:lang="da">Birgitte Dall</persName>
	    <birth notBefore="1912" notAfter="1912">1912</birth>
	    <death notBefore="1989" notAfter="1989">1989</death>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book conservator</occupation>
	  </person>
	  <person xml:id="BjaPet01" sex="1" role="owner">
	    <persName xml:lang="is">Bjarni Pétursson</persName>
	    <birth notBefore="1681" notAfter="1681">1681</birth>
	    <death notBefore="1768-04-15" notAfter="1768-04-15">15 April 1768</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Staðarhóll</settlement>
		<region type="parish">Saurbæjarhreppur</region>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Sýslumaður</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 188</bibl>
	  </person>
	  <person xml:id="Bje01" sex="1" role="scholar" rend="nolist">
	    <persName xml:lang="da">Hans Christensen Bjerg</persName>
	    <occupation
            >Archivist at The Danish National Archives (Rigsarkivet)</occupation>
	  </person>
	  <person xml:id="BjoMag02" sex="1" role="owner">
	    <persName xml:lang="is">Björn Magnússon</persName>
	    <birth notBefore="1623" notAfter="1623">1623</birth>
	    <death notBefore="1697" notAfter="1697">1697</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Munkaþverá</settlement>
		<region type="parish">Öngulstaðahreppur</region>
		<region type="county">Eyjafjarðarsýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I. pp. 235-236</bibl>
	  </person>
	  <person xml:id="BonFis01" sex="1" role="scholar">
	    <persName xml:lang="la">Bonifatius Fischer</persName>
	    <birth notBefore="1915" notAfter="1915">20 August 1915</birth>
	    <death notBefore="1997" notAfter="1997">19 April 1997</death>
	    <residence>
	      <placeName>
		<settlement type="city">Beuron</settlement>
		<country key="D">Germany</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="BrySve01" sex="1" role="scholar">
	    <persName xml:lang="is">Brynjólfur Sveinsson</persName>
	    <persName xml:lang="la">Lupus loricatus</persName>
	    <birth
              notBefore="1605-09-14"
              notAfter="1605-09-14"
            >14 September 1605</birth>
	    <death notBefore="1675-08-05" notAfter="1675-08-05">5 August 1675</death>
	    <residence>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 286-287</bibl>
	  </person>
	  <person xml:id="BryThor01" sex="1" role="owner">
	    <persName xml:lang="is">Brynjólfur Þórðarson</persName>
	    <persName xml:lang="is">Brynjólfur Thorlacius</persName>
	    <persName xml:lang="la">Brynulfus Theodori</persName>
	    <birth
              notBefore="1681-09-28"
              notAfter="1681-09-28"
            >28 September 1681</birth>
	    <death
              notBefore="1762-11-01"
              notAfter="1762-11-01"
            >1 November 1762</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Hlíðarendi</settlement>
		<region type="parish">Fljótshlíðarhreppur</region>
		<region type="county">Rangárvallasýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 288</bibl>
	  </person>
	  <person xml:id="BusSke01" sex="1" role="relative">
	    <persName xml:lang="da">Busk Skenk</persName>
	    <death notBefore="1551" notAfter="1551">1551</death>
	    <residence>
	      <placeName>
		<region type="geog">Fyn</region>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Lord of Brudager and Rygaard</occupation>
	  </person>
	  <person xml:id="CarLun01" sex="1" role="binder" rend="nolist">
	    <persName xml:lang="da">Carl Lund</persName>
	  </person>
	  <person xml:id="ClaUrn01" sex="1" role="relative">
	    <persName xml:lang="da">Claus Urne</persName>
	    <death notBefore="1531" notAfter="1531">1531</death>
	    <residence>
	      <placeName>
		<region type="geog">Fyn</region>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Lord of Hindemae</occupation>
	  </person>
	  <person xml:id="EggBjo01" sex="1" role="owner">
	    <persName xml:lang="is">Eggert Björnsson</persName>
	    <birth notBefore="1612" notAfter="1612">1612</birth>
	    <death notBefore="1681-06-14" notAfter="1681-06-14">14 June 1681</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Skarð</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 314</bibl>
	  </person>
	  <person xml:id="EinOdd01" sex="1" role="owner">
	    <persName xml:lang="is">Einar Oddsson</persName>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <note>Sýslumaður for Húnavatnssýsla 1495-1510.</note>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 377</bibl>
	  </person>
	  <person xml:id="EvaWed01" sex="2" role="cataloguer" rend="nolist">
	    <persName xml:lang="da">Eva Wedervang-Jensen</persName>
	    <birth notBefore="1974-03-26" notAfter="1974-03-26">26 March 1974</birth>
	    <residence>
	      <placeName>
		<settlement type="city">København</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="FinJon02" sex="1" role="scholar">
	    <persName xml:lang="is">Finnur Jónsson</persName>
	    <birth notBefore="1858-05-29" notAfter="1858-05-29">29 May 1858</birth>
	    <death notBefore="1934-03-30" notAfter="1934-03-30">30 March 1934</death>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 12-13</bibl>
	  </person>
	  <person xml:id="FreRos01" sex="1" role="owner">
	    <persName xml:lang="da">Frederik Rostgaard</persName>
	    <birth
              notBefore="1671-08-30"
              notAfter="1671-08-30"
            >30 August 1671 <placeName><settlement
                  type="manor"
                >Krogerup, near Humlebæk</settlement><region
                  type="geog"
                >Zealand</region><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death
              notBefore="1745-04-25"
              notAfter="1745-04-25"
            >25 April 1745 <placeName><settlement
                  type="manor"
                >Krogerup</settlement><region
                  type="geog"
                >Zealand</region><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <bibl><ref
                target="DBL"
              >Dansk biografisk Leksikon</ref> XX, pp. 189-93</bibl>
	  </person>
	  <person xml:id="GisMag03" sex="1" role="correspondent author owner">
	    <persName xml:lang="is">Gísli Magnússon</persName>
	    <birth notBefore="1621" notAfter="1621">1621</birth>
	    <death notBefore="1696-06-04" notAfter="1696-06-04">4 June 1696</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Hlíðarendi</settlement>
		<region type="county">Rangárvallasýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 67-68</bibl>
	  </person>
	  <person xml:id="GisThor03" sex="1" role="owner">
	    <persName xml:lang="is">Gísli Þórðarson</persName>
	    <birth notBefore="1545" notAfter="1545">1545</birth>
	    <death notBefore="1619" notAfter="1619">1619</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 82-83</bibl>
	  </person>
	  <person xml:id="GudHak02" sex="2" role="owner">
	    <persName xml:lang="is">Guðrún Hákonardóttir</persName>
	    <birth notBefore="1659" notAfter="1659">1659</birth>
	    <death notBefore="1745" notAfter="1745">1745</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Sólheimar</settlement>
		<region type="county">Skaftafellssýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref
                target="IsAev"
              >Íslenzkar æviskrár</ref> IV, pp. 105-106 [Páll Ámundason yngsti]</bibl>
	  </person>
	  <person xml:id="GudJon08" sex="1" role="undetermined">
	    <persName xml:lang="is">Guðmundur Jónsson</persName>
	    <persName xml:lang="is">Guðmundur Skagfjörð</persName>
	    <birth
              notBefore="1758-10-28"
              notAfter="1758-10-28"
            >28 October 1758</birth>
	    <death
              notBefore="1844-09-17"
              notAfter="1844-09-17"
            >17 September 1844</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Leirárgarðar</settlement>
		<region type="compass">Southern</region>
		<region type="county">Borgarfjarðarsýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Printer</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 182</bibl>
	  </person>
	  <person xml:id="GudSte03" sex="2" role="owner">
	    <persName xml:lang="is">Guðríður Stefánsdóttir</persName>
	    <birth notBefore="1639" notAfter="1639">1639</birth>
	    <death
              notBefore="1728-02-14"
              notAfter="1728-02-14"
            >14 February 1728</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Húsafell</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref
                target="IsAev"
              >Íslenzkar æviskrár</ref> II, pp. 334-335 [Helgi Grímsson]</bibl>
	  </person>
	  <person xml:id="GudThor01" sex="1" role="owner">
	    <persName xml:lang="is">Guðbrandur Þorláksson</persName>
	    <birth notBefore="1541" notAfter="1542">1541 or 1542</birth>
	    <death notBefore="1627-07-20" notAfter="1627-07-20">20 July 1627</death>
	    <residence>
	      <placeName>
		<settlement type="institution">Hólar</settlement>
		<region type="county">Skagafjarðarsýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 114-115</bibl>
	  </person>
	  <person xml:id="GudVig01" sex="1" role="scholar">
	    <persName xml:lang="is">Guðbrandur Vigfússon</persName>
	    <birth notBefore="1827-03-13" notAfter="1827-03-13">13 March 1827</birth>
	    <death
              notBefore="1899-01-31"
              notAfter="1899-01-31"
            >31 January 1899</death>
	    <residence>
	      <placeName>
		<settlement type="city">Oxford</settlement>
		<country key="UK">United Kingdom</country>
	      </placeName>
	    </residence>
	    <occupation>Scholar</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 114</bibl>
	  </person>
	  <person xml:id="HakArn01" sex="1" role="owner">
	    <persName xml:lang="is">Hákon Árnason</persName>
	    <birth notBefore="1620" notAfter="1630">1620s</birth>
	    <death notBefore="1699" notAfter="1699">1699</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Vatnshorn</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 230</bibl>
	    <bibl><ref target="Lrmt">Lögréttumannatal</ref> pp. 209-210</bibl>
	  </person>
	  <person xml:id="HalHal02" sex="1" role="owner">
	    <persName xml:lang="is">Hallur Hallvarðsson</persName>
	    <birth
              notBefore="1520"
              notAfter="1560"
            >The middle of the sixteenth century</birth>
	    <death notBefore="1618" notAfter="1618">1618</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Bjarnarnes</settlement>
		<region type="county">Skaftafellssýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 298</bibl>
	  </person>
	  <person xml:id="HalJon02" sex="1" role="marginal owner scribe">
	    <persName xml:lang="is">Halldór Jónsson</persName>
	    <birth notBefore="1626" notAfter="1626">1626</birth>
	    <death notBefore="1704-05-15" notAfter="1704-05-15">15 May 1704</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Reykholt</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 259-260</bibl>
	    <note
            >A Halldór Jónsson signed a note in AM 170 fol. certifying the ownership of Þorleifur Kláusson. It is uncertain, whether this  Halldór Jónsson is identical with the priest Halldór Jónsson, but the priest and Þorleifur both were residents at Skálholt at the same time, and therefore, undoubtedly, were acquainted.</note>
	    <note>Possibly the correspondent Halthorus Jonæus (AM 1058 4to V).</note>
	  </person>
	  <person xml:id="HanBjo01" sex="1" role="owner">
	    <persName xml:lang="is">Hannes Björnsson</persName>
	    <birth notBefore="1631" notAfter="1631">1631</birth>
	    <death notBefore="1704" notAfter="1704">1704</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Saurbær</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 305-306</bibl>
	  </person>
	  <person xml:id="HanHal01" sex="1" role="owner">
	    <persName xml:lang="is">Hannes Halldórsson</persName>
	    <birth
              notBefore="1668-02-04"
              notAfter="1668-02-04"
            >4 February 1668</birth>
	    <death
              notBefore="1731-11-30"
              notAfter="1731-11-30"
            >30 November 1731</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Reykholt</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 313</bibl>
	  </person>
	  <person xml:id="HanOla01" sex="1" role="marginal">
	    <persName xml:lang="is">Hannes Ólafsson</persName>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="HelGri01" sex="1" role="scribe author">
	    <persName xml:lang="is">Helgi Grímsson</persName>
	    <birth notBefore="1622" notAfter="1622">1622</birth>
	    <death notBefore="1691-08-02" notAfter="1691-08-02">2 August 1691</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Húsafell</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 334-335</bibl>
	  </person>
	  <person xml:id="HjaJon01" sex="1" role="owner">
	    <persName xml:lang="is">Hjalti Jónsson</persName>
	    <birth notBefore="1600" notAfter="1700">1600-1700</birth>
	    <death notBefore="1700" notAfter="1800">1700-1800</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Meðalnes</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="HogThor01" sex="1" role="owner">
	    <persName xml:lang="is">Högni Þorleifsson</persName>
	    <birth notBefore="1590" notAfter="1610">c. 1600</birth>
	    <death notBefore="1627" notAfter="1710">After 1663</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Stórabakka</settlement>
		<region type="county">Múlasýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="HolPar01" sex="1" role="owner marginal">
	    <persName xml:lang="da">Holger Parsberg</persName>
	    <persName xml:lang="la">Oligerus Parsberg</persName>
	    <birth
              notBefore="1636-08-31"
              notAfter="1636-08-31"
            >31 August 1636 <placeName><settlement
                  type="farm"
                >Eskjær</settlement><settlement
                  type="village"
                >Salling</settlement><region
                  type="geog"
                >Jutland</region><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death notBefore="1692-05-03" notAfter="1692-05-03">3 May 1692 <placeName
              ><settlement type="city">Copenhagen</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <occupation>High Court judge, Titular Councillor of State (<foreign
                xml:lang="da"
              >Etatsråd</foreign>)</occupation>
	    <bibl><ref
                target="DanBioLex"
              >Dansk biografisk Lexikon</ref> XII, p. 548</bibl>
	  </person>
	  <person xml:id="HreBen01" sex="1" role="scholar">
	    <persName xml:lang="is">Hreinn Benediktsson</persName>
	    <birth notBefore="1928" notAfter="1928">10 October 1928</birth>
	    <death notBefore="2005" notAfter="2005">7 January 2005</death>
	    <residence>
	      <placeName>
		<settlement type="city">Reykjavík</settlement>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="IanKir01" sex="1" role="scholar">
	    <persName xml:lang="en">Ian J. Kirby</persName>
	  </person>
	  <person xml:id="IllVig02" sex="1" role="undetermined">
	    <persName xml:lang="is">Illugi Vigfússon</persName>
	    <birth notBefore="1560" notAfter="1580">c. 1570</birth>
	    <death notBefore="1634" notAfter="1634">1634</death>
	    <note>AM 325 II 4to</note>
	  </person>
	  <person xml:id="IngDon01" sex="2" role="scholar" rend="nolist">
	    <persName xml:lang="da">Inger Dons</persName>
	  </person>
	  <person xml:id="IveJen01" sex="1" role="owner">
	    <persName xml:lang="no">Iver Jensen Jernskæg</persName>
	    <birth notBefore="1500" notAfter="1510">c. 1505</birth>
	    <death notBefore="1570" notAfter="1570">1570</death>
	    <occupation>Lord of Oddenstrup and Fritsø, <foreign
                xml:lang="da"
              >lensmand</foreign> of Bratsberg</occupation>
	  </person>
	  <person xml:id="JenRos01" sex="1" role="owner">
	    <persName xml:lang="da">Jens Rosenkrantz</persName>
	    <birth
              notBefore="1640-12-28"
              notAfter="1640-12-28"
            >18 December 1640</birth>
	    <death
              notBefore="1695-01-13"
              notAfter="1695-01-13"
            >13 January 1695 <placeName><settlement
                  type="city"
                >København</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Titular Councillor of State (<foreign
                xml:lang="da"
              >Etatsråd</foreign>)</occupation>
	    <bibl><ref
                target="DanBioLex"
              >Dansk biografisk Lexikon</ref> XIV, p. 250</bibl>
	  </person>
	  <person xml:id="JesFri01" sex="1" role="relative">
	    <persName xml:lang="da">Jesper Friis</persName>
	    <birth notBefore="1436" notAfter="1436">1436</birth>
	    <death notBefore="1504" notAfter="1504">1504</death>
	    <residence>
	      <placeName>
		<region type="geog">Fyn</region>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Lord of Lundby and Hesselager</occupation>
	  </person>
	  <person xml:id="JonAda01" sex="1" role="cataloguer" rend="nolist">
	    <persName xml:lang="en">Jonathan Adams</persName>
	    <birth
              notBefore="1971-12-19"
              notAfter="1971-12-19"
            >19 December 1971 <placeName><settlement
                  type="city"
                >Weymouth</settlement><country
                  key="UK"
                >United Kingdom</country></placeName></birth>
	    <residence>
	      <placeName>
		<settlement type="city">København</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="JonErl01" sex="1" role="scribe">
	    <persName xml:lang="is">Jón Erlendsson</persName>
	    <birth notBefore="1600" notAfter="1610">1600-1610</birth>
	    <death notBefore="1672-08" notAfter="1672-08">August 1672</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Villingaholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, pp. 105-106</bibl>
	  </person>
	  <person xml:id="JonHak01" sex="1" role="scribe">
	    <persName xml:lang="is">Jón Hákonarson</persName>
	    <birth notBefore="1658" notAfter="1658">1658</birth>
	    <death notBefore="1748" notAfter="1748">1748</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Vatnshorn</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Farmer</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 140</bibl>
	  </person>
	  <person xml:id="JonHak02" sex="1" role="owner">
	    <persName xml:lang="is">Jón Hákonarson</persName>
	    <birth notBefore="1340" notAfter="1360">c. 1350</birth>
	    <death notBefore="1400" notAfter="1420">c. 1410</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Víðidalstunga</settlement>
		<region type="county">Húnavatnssýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Farmer, chieftain</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 140</bibl>
	  </person>
	  <person xml:id="JonHel03" sex="1" role="scholar">
	    <persName xml:lang="is">Jón Helgason</persName>
	    <birth notBefore="1899" notAfter="1899">1899</birth>
	    <death notBefore="1986" notAfter="1986">1986</death>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="JonLou01" sex="2" role="scholar">
	    <persName xml:lang="da">Jonna Louis-Jensen</persName>
	    <birth notBefore="1936" notAfter="1936">21 October 1936</birth>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="JonMag01" sex="1" role="owner">
	    <persName xml:lang="is">Jón Magnússon</persName>
	    <birth notBefore="1600" notAfter="1675">Between 1600 and 1675</birth>
	    <death notBefore="1700" notAfter="1775">Between 1700 and 1775</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <note>AM 407 4to.</note>
	  </person>
	  <person xml:id="JonMar01" sex="1" role="marginal">
	    <persName xml:lang="is">Jón Marteinsson</persName>
	    <birth notBefore="1600" notAfter="1600">1600</birth>
	    <death notBefore="1700" notAfter="1700">1700</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <note>AM 75 a fol.</note>
	  </person>
	  <person xml:id="JonSte01" sex="1" role="owner">
	    <persName xml:lang="is">Jón Steindórsson</persName>
	    <persName xml:lang="is">Jón Steinþórsson</persName>
	    <birth notBefore="1609" notAfter="1609">1609</birth>
	    <death
              notBefore="1672-02-18"
              notAfter="1672-02-18"
            >18 February 1672</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Knörr</settlement>
		<region type="county">Snæfellsnessýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 279</bibl>
	    <note>Possibly scribe of AM 252 4to.</note>
	  </person>
	  <person xml:id="JonThor12" sex="1" role="scribe">
	    <persName xml:lang="is">Jón Þorláksson</persName>
	    <birth notBefore="1643" notAfter="1643">1643</birth>
	    <death notBefore="1712" notAfter="1712">1712</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Berunes</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 315</bibl>
	  </person>
	  <person xml:id="KarNie01" sex="1" role="scholar" rend="nolist">
	    <persName xml:lang="da">Karl Martin Nielsen</persName>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="KirWol01" sex="2" role="scholar">
	    <persName xml:lang="da">Kirsten Wolf</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Madison</settlement>
		<region type="state">Wisconsin</region>
		<country key="USA">USA</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="KriKal01" sex="1" role="scholar">
	    <persName xml:lang="da">Kristian Peter Erasmus Kålund</persName>
	    <birth
              notBefore="1844-08-19"
              notAfter="1844-08-19"
            >19 August 1844 <placeName><settlement
                  type="village"
                >Søllested</settlement><region
                  type="geog"
                >Lolland</region><country
                  key="DK"
                >Danmark</country></placeName></birth>
	    <death notBefore="1919-07-04" notAfter="1919-07-04">4 July 1919 <placeName
              ><settlement type="city">Frederiksberg</settlement><country
                  key="DK"
                >Danmark</country></placeName></death>
	    <occupation>Librarian, scholar</occupation>
	    <bibl><ref
                target="DBL"
              >Dansk Biografisk Leksikon</ref> XII, pp. 273-275</bibl>
	  </person>
	  <person xml:id="MagAra01" sex="1" role="owner">
	    <persName xml:lang="is">Magnús Arason</persName>
	    <birth notBefore="1684" notAfter="1684">1684</birth>
	    <death
              notBefore="1728-01-19"
              notAfter="1728-01-19"
            >19 January 1728</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Captain</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, pp. 405-406</bibl>
	    <bibl><ref target="MT1703">Manntal á Íslandi árið 1703</ref> p. 543</bibl>
	  </person>
	  <person xml:id="MagBjo03" sex="1" role="owner">
	    <persName xml:lang="is">Magnús Björnsson</persName>
	    <birth notBefore="1595" notAfter="1595">1595</birth>
	    <death
              notBefore="1662-12-06"
              notAfter="1662-12-06"
            >6 December 1662</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Munkaþverárklaustur</settlement>
		<region type="county">Eyjafjarðarsýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 411</bibl>
	  </person>
	  <person xml:id="MagMag01" sex="1" role="owner">
	    <persName xml:lang="is">Magnús Magnússon</persName>
	    <birth notBefore="1686" notAfter="1686">1686</birth>
	    <death notBefore="1703" notAfter="1730">Between 1703 and 1730</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref target="MT1703">Manntal á Íslandi árið 1703</ref> p. 236</bibl>
	    <bibl><ref target="Lrmt">Lögréttumannatal</ref> p. 362</bibl>
	    <note
            >AM 63 8vo: When seventeen years old, Magnús was living at his parents' farm, Bassastaðir, in Strandasýsla. Árni Magnússon acquired the manuscript after Magnús' death, so he must have passed it on some time before 1730.</note>
	  </person>
	  <person xml:id="MagMag04" sex="1" role="scribe">
	    <persName xml:lang="is">Magnús Magnússon</persName>
	    <birth notBefore="1669" notAfter="1669">1669</birth>
	    <death notBefore="1720-04" notAfter="1720-04">April 1720</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Hvammur</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 443</bibl>
	  </person>
	  <person xml:id="MagThor04" sex="1" role="scribe">
	    <persName xml:lang="is">Magnúss Þórhallsson</persName>
	    <occupation>Priest</occupation>
	    <note>One of the two scribes of Flateyarbók</note>
	  </person>
	  <person xml:id="MarEin01" sex="1" role="undetermined">
	    <persName xml:lang="is">Marteinn Einarsson</persName>
	    <birth notBefore="1475" notAfter="1515">c. 1500</birth>
	    <death notBefore="1576" notAfter="1576">1576</death>
	    <residence>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, pp. 476-477</bibl>
	  </person>
	  <person xml:id="MarGud01" sex="2" role="relative">
	    <persName xml:lang="is">Margrét Guðmundardóttir</persName>
	    <note>Wife of <name
                type="person"
                key="ThorJon08"
              >Þorgeir Jónsson</name></note>
	  </person>
	  <person xml:id="MarLun01" sex="2" role="conservator" rend="nolist">
	    <persName xml:lang="da">Marianne Lund Pedersen</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book conservator</occupation>
	  </person>
	  <person xml:id="MarOve01" sex="2" role="scholar">
	    <persName xml:lang="da">Mariane Overgaard</persName>
	    <birth
              notBefore="1941-12-14"
              notAfter="1941-12-14"
            >17 December 1941</birth>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="MatDri01" sex="1" role="cataloguer" rend="nolist">
	    <persName xml:lang="en">Matthew James Driscoll</persName>
	    <birth notBefore="1954-05-15" notAfter="1954-05-15">15 May 1954</birth>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="MatTve01" sex="1" role="scholar">
	    <persName xml:lang="no">Mattias Tveitane</persName>
	    <birth notBefore="1927" notAfter="1927">1927</birth>
	    <death notBefore="1985" notAfter="1985">1985</death>
	    <residence>
	      <placeName>
		<settlement type="city">Bergen</settlement>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="MetJak01" sex="2" role="conservator" rend="nolist">
	    <persName xml:lang="da">Mette Jakobsen</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book conservator</occupation>
	  </person>
	  <person xml:id="MetPou01" sex="2" role="scholar" rend="nolist">
	    <persName xml:lang="da">Mette Poulsen</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="NikOdd01" sex="1" role="annotator">
	    <persName xml:lang="is">Nikulás Oddsson</persName>
	    <birth notBefore="1555" notAfter="1555">1555</birth>
	    <death notBefore="1621" notAfter="1641">c. 1631</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Kjallaksstaðir</settlement>
		<region type="county">Dalasýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <placeName>
		<settlement type="farm">Brekkubær</settlement>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 491</bibl>
	  </person>
	  <person xml:id="OluNie01" sex="1" role="owner">
	    <persName xml:lang="da">Oluf Nielssøn</persName>
	  </person>
	  <person xml:id="OgmOgm01" sex="1" role="scribe">
	    <persName xml:lang="is">Ögmundur Ögmundsson</persName>
	  </person>
	  <person xml:id="OttFri01" sex="1" role="owner">
	    <persName xml:lang="da">Friis, Otto</persName>
	    <residence>
	      <placeName>
		<settlement type="village">Salling</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="Ovi01" sex="1" role="poet">
	    <persName xml:lang="la">Ovid</persName>
	    <persName xml:lang="la">Publus Ovidius Naso</persName>
	    <birth
              notBefore="-0043-03-20"
              notAfter="-0043-03-20"
            >20 March 43 BC <placeName><settlement
                  type="city"
                >Sulmona</settlement><country
                  key="IT"
                >Italy</country></placeName></birth>
	    <death notBefore="0017" notAfter="0018">17 or 18 AD <placeName><settlement
                  type="city"
                >Tomis (Constanta)</settlement><country
                  key="RO"
                >Romania</country></placeName></death>
	  </person>
	  <person xml:id="PalAmu01" sex="1" role="owner">
	    <persName xml:lang="is">Páll Ámundason (elsti)</persName>
	    <birth notBefore="1642" notAfter="1642">1642</birth>
	    <death notBefore="1709" notAfter="1709">1709</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Kolfreyjustaður</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 105</bibl>
	    <note>AM 466 fol., AM 144 4to, Rask 68.</note>
	  </person>
	  <person xml:id="PalAmu02" sex="1" role="owner">
	    <persName xml:lang="is">Páll Ámundason (yngsti)</persName>
	    <birth notBefore="1659" notAfter="1659">1659</birth>
	    <death notBefore="1703" notAfter="1703">1703</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Sólheimar</settlement>
		<region type="geog">Mýrdalur</region>
		<region type="county">Skaftafellssýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, pp. 105-106</bibl>
	    <note>AM 66 fol.</note>
	  </person>
	  <person xml:id="PalHal02" sex="1" role="poet">
	    <persName xml:lang="is">Páll Hallsson</persName>
	    <persName xml:lang="la">Paulus Hallerius</persName>
	    <birth notBefore="1620" notAfter="1630">1620-1630</birth>
	    <death notBefore="1663" notAfter="1663">1663</death>
	    <residence>
	      <placeName>
		<settlement type="city">Ringsted</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 120</bibl>
	    <note>AM 1031 4to, AM 421 12mo (?).</note>
	  </person>
	  <person xml:id="PalJonVid01" sex="1" role="owner">
	    <persName xml:lang="is">Páll Jónsson Vídalín</persName>
	    <birth notBefore="1767" notAfter="1767">1767</birth>
	    <death notBefore="1727-07-18" notAfter="1727-07-18">18 July 1727</death>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="PedLaa01" sex="1" role="scholar">
	    <persName xml:lang="da">Peder Laale</persName>
	    <birth
              notBefore="1300"
              notAfter="1350"
            >1300-tallets første halvdel</birth>
	    <death notBefore="1350" notAfter="1400">1300-tallets anden halvdel</death>
	  </person>
	  <person xml:id="PerRaev01" sex="1" role="poet">
	    <persName xml:lang="da">Ræv Lille, Per</persName>
	    <persName xml:lang="da">Per Reff Lyllæ</persName>
	    <occupation>Monk?</occupation>
	    <bibl><ref target="DBL">Dansk biografisk Leksikon</ref> XX, p. 377</bibl>
	  </person>
	  <person xml:id="PetFoo01" sex="1" role="scholar">
	    <persName xml:lang="en">Peter Foote</persName>
	    <birth notBefore="1924" notAfter="1924">1924</birth>
	    <residence>
	      <placeName>
		<settlement type="city">London</settlement>
		<country key="UK">United Kingdom</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="ProLav01" sex="1" role="owner">
	    <persName xml:lang="no">Pros Lavritssøn</persName>
	    <residence>
	      <placeName>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="SigBjo01" sex="1" role="owner">
	    <persName xml:lang="is">Sigurður Björnsson</persName>
	    <birth
              notBefore="1643-02-01"
              notAfter="1643-02-01"
            >1 February 1643</birth>
	    <death
              notBefore="1723-09-03"
              notAfter="1723-09-03"
            >3 September 1723</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Saurbær</settlement>
		<region type="county">Kjósarsýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, pp. 212-213</bibl>
	  </person>
	  <person xml:id="SigJon09" sex="1" role="owner">
	    <persName xml:lang="is">Sigurður Jónsson</persName>
	    <birth notBefore="1618" notAfter="1618">1618</birth>
	    <death notBefore="1677-03-04" notAfter="1677-03-04">4 March 1677</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Einarsnes</settlement>
		<region type="county">Mýrasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 233</bibl>
	  </person>
	  <person xml:id="SnoStu01" sex="1" role="author">
	    <persName xml:lang="is">Snorri Sturluson</persName>
	    <birth notBefore="1178" notAfter="1178">1178</birth>
	    <death
              notBefore="1241-09-23"
              notAfter="1241-09-23"
            >23 September 1241</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Borg</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögsögumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 306</bibl>
	  </person>
	  <person xml:id="SteGis01" sex="1" role="owner">
	    <persName xml:lang="is">Steindór Gíslason</persName>
	  </person>
	  <person xml:id="SteJon03" sex="1" role="owner">
	    <persName xml:lang="is">Steinn Jónsson</persName>
	    <birth notBefore="1660-08-30" notAfter="1660-08-30">30 August 1660</birth>
	    <death
              notBefore="1739-12-03"
              notAfter="1739-12-03"
            >3 December 1739</death>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, pp. 351-52</bibl>
	  </person>
	  <person xml:id="SteKar01" sex="1" role="scholar">
	    <persName xml:lang="is">Stefán Karlsson</persName>
	    <birth
              notBefore="1928-12-02"
              notAfter="1928-12-02"
            >2 December 1928</birth>
	    <occupation>Scholar</occupation>
	  </person>
	  <person
            xml:id="ThoBar01"
            sex="1"
            role="owner loaner correspondent official annotator"
          >
	    <persName xml:lang="da">Thomas Bartholin</persName>
	    <birth
              notBefore="1659-03-29"
              notAfter="1659-03-29"
            >29 March 1659 <placeName><settlement
                  type="city"
                >Roskilde</settlement><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death
              notBefore="1690-11-05"
              notAfter="1690-11-05"
            >5 November 1690 <placeName><settlement
                  type="city"
                >Copenhagen</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <occupation>Antiquarian</occupation>
	    <bibl><ref
                target="DBL"
              >Dansk Biografisk Leksikon</ref> II, pp. 214-16</bibl>
	  </person>
	  <person xml:id="ThoCar01" sex="1" role="scholar">
	    <persName xml:lang="sw">Thorsten Carlsson</persName>
	  </person>
	  <person xml:id="ThorArn03" sex="1" role="owner">
	    <persName xml:lang="is">Þorleifur Árnason</persName>
	  </person>
	  <person xml:id="ThorArn04" sex="1" role="addressee">
	    <persName xml:lang="is">Þórður Árnason</persName>
	  </person>
	  <person xml:id="ThorEin01" sex="1" role="owner">
	    <persName xml:lang="is">Þorleifur Einarsson</persName>
	    <death notBefore="1627" notAfter="1700">after 1627</death>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="ThorHel01" sex="1" role="scholar">
	    <persName xml:lang="is">Þorsteinn Helgason</persName>
	    <birth
              notBefore="1806-02-12"
              notAfter="1806-02-12"
            >12 February 1806</birth>
	    <death notBefore="1839-03-07" notAfter="1839-03-07">7 March 1839</death>
	    <occupation>Priest</occupation>
	  </person>
	  <person xml:id="ThorIll01" sex="1" role="undetermined">
	    <persName xml:lang="is">Þorbergur Illugason</persName>
	  </person>
	  <person xml:id="ThorIll02" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Illugason</persName>
	  </person>
	  <person xml:id="ThorJon06" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Jónsson</persName>
	    <birth notBefore="1599" notAfter="1619">c. 1609</birth>
	    <death
              notBefore="1670-10-27"
              notAfter="1670-10-27"
            >27 October 1670</death>
	    <occupation>Priest</occupation>
	  </person>
	  <person xml:id="ThorJon07" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Jónsson</persName>
	    <birth notBefore="1672" notAfter="1672">1672</birth>
	    <death notBefore="1720-08-21" notAfter="1720-08-21">21 August 1720</death>
	    <occupation>Priest</occupation>
	  </person>
	  <person xml:id="ThorJon08" sex="1" role="owner">
	    <persName xml:lang="is">Þorgeir Jónsson</persName>
	    <birth notBefore="1651" notAfter="1671">c. 1661</birth>
	    <death notBefore="1742" notAfter="1742">1742</death>
	  </person>
	  <person xml:id="ThorJon12" sex="1" role="undetermined">
	    <persName xml:lang="is">Þorsteinn Jónsson</persName>
	    <birth notBefore="1620" notAfter="1622">c. 1621</birth>
	    <death notBefore="1699" notAfter="1699">1699</death>
	    <residence>
	      <date from="1672" to="1682">1672-1682</date>
	      <placeName>
		<settlement type="farm">Eiðar</settlement>
		<region type="county">S-Múl.</region>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1682" to="1699">1682-1699</date>
	      <placeName>
		<settlement type="farm">Gilsárteigur</settlement>
		<region type="parish">Fljótsdalshérað</region>
		<region type="county">S-Múl.</region>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> V, p. 213</bibl>
	  </person>
	  <person xml:id="ThorMag11" sex="1" role="owner">
	    <persName xml:lang="is">Þorvarður Magnússon</persName>
	    <birth notBefore="1623" notAfter="1623">1623</birth>
	    <death notBefore="1684" notAfter="1684">1684</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Bær</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref
                target="IsArt"
              >Íslenzkar ártíðarskrár</ref>, pp. 196, 208</bibl>
	  </person>
	  <person xml:id="ThorSte02" sex="1" role="owner">
	    <persName xml:lang="is">Þorvaldur Stefánsson</persName>
	    <birth notBefore="1666" notAfter="1666">1666</birth>
	    <death notBefore="1749" notAfter="1749">1749</death>
	    <residence>
	      <date from="1700" to="1710">1700-1710</date>
	      <placeName>
		<settlement type="farm">Gilsárteigur</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1710" to="1749">1710-1749</date>
	      <placeName>
		<settlement type="farm">Hof i Vopnafirði</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsArt">Íslenzkar ártíðarskrár</ref> V, pp. 247</bibl>
	  </person>
	  <person xml:id="ThorThor05" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Þorláksson</persName>
	    <persName xml:lang="la">Thorlacius</persName>
	    <birth notBefore="1637-09-14" notAfter="1637-09-14">14 August 1637</birth>
	    <death notBefore="1697-03-16" notAfter="1697-03-16">3 March 1697</death>
	    <residence>
	      <date from="1654" to="1697">1654-97</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	  </person>
	  <person xml:id="ThorThor09" sex="1" role="owner">
	    <persName xml:lang="is">Þorlákur Þórðarson</persName>
	    <birth notBefore="1675-05-02" notAfter="1675-05-02">2 May 1675</birth>
	    <death
              notBefore="1697-11-04"
              notAfter="1697-11-04"
            >4 November 1697</death>
	    <occupation>Rektor</occupation>
	  </person>
	  <person xml:id="ThorTor01" sex="1" role="owner scholar reporter marginal">
	    <persName xml:lang="is">Þormóður Torfason</persName>
	    <persName xml:lang="la">Thormodus Torfæus</persName>
	    <birth notBefore="1636-05-27" notAfter="1636-05-27">27 May 1636 <placeName
              ><region type="geog">Engey</region><country
                  key="IS"
                >Iceland</country></placeName></birth>
	    <death
              notBefore="1719-01-31"
              notAfter="1719-01-31"
            >31 January 1719 <placeName><settlement
                  type="farm"
                >Stangeland</settlement><region
                  type="geog"
                >Karmøya</region><country
                  key="NO"
                >Norway</country></placeName></death>
	    <residence>
	      <date from="1636" to="1654">1636-1654</date>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1654" to="1657">1654-1657</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1657" to="1658">1657-58</date>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1658" to="1659">1658-59</date>
	      <placeName>
		<settlement type="city">Stavanger</settlement>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1659" to="1664">1659-64</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1664" to="1719">1664-1719</date>
	      <placeName>
		<settlement type="farm">Stangeland</settlement>
		<region type="geog">Karmøya</region>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <bibl><ref
                target="DBL"
              >Dansk biografisk Leksikon</ref> XXIV, pp. 196-99</bibl>
	  </person>
	  <person xml:id="ThrGer01" sex="1" role="owner">
	    <persName>Þróndr Gerðarsson (or Garðarsson)</persName>
	    <death notBefore="1381" notAfter="1381">1381</death>
	    <residence>
	      <placeName>
		<settlement type="city">Nidaros (Trondheim)</settlement>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <occupation>Archbishop</occupation>
	  </person>
	  <person xml:id="TueGad01" sex="1" role="scholar" rend="nolist">
	    <persName xml:lang="da">Tue Riise Gad</persName>
	    <birth notBefore="1918" notAfter="1918">17 October 1918 <placeName
              ><settlement type="city">Værløse</settlement></placeName></birth>
	    <death notBefore="2001" notAfter="2001">2001</death>
	    <occupation>Librarian, author</occupation>
	  </person>
	  <person xml:id="Urb01" sex="1" role="addresee">
	    <persName xml:lang="la">Urban V</persName>
	    <persName xml:lang="fr">Guillaume de Grimoard</persName>
	    <birth notBefore="1310" notAfter="1310">1310 
	    <placeName><settlement type="castle">Grisac</settlement><region
                  type="county"
                >Languedoc</region><country
                  key="FR"
                >France</country></placeName></birth>
	    <death notBefore="1370" notAfter="1370">19 December 1370 <placeName
              ><settlement type="city">Avignon</settlement><country
                  key="FR"
                >France</country></placeName></death>
	    <occupation>Pope (1362-1370)</occupation>
	  </person>
	  <person xml:id="VerDah01" sex="1" role="scholar">
	    <persName xml:lang="da">Verner Dahlerup</persName>
	    <birth notBefore="1859" notAfter="1859">1859</birth>
	    <death notBefore="1938" notAfter="1938">1938</death>
	    <occupation>Linguist, lexicographer, philologist</occupation>
	  </person>
	  <person xml:id="VigJon06" sex="1" role="undetermined">
	    <persName xml:lang="is">Vigfús Jónsson</persName>
	    <death notBefore="1585" notAfter="1605">c. 1595</death>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	  </person>
	</listPerson>
	<listPerson n="Greek">
        <person xml:id="V2-29949">
          <sex value="1" />
          <persName type="full" key="Qemistoklh3s">Θεμιστοκλῆς</persName>
          <birth notAfter="-0501" notBefore="-0550">
            <placeName key="Phrearrhioi">Phrearrhioi</placeName>
          </birth>
          <floruit>s.vi BC</floruit>
          <note type="editorial">dub.</note>
          <bibl>[Themist.], <title>Ep.</title> viii p. 749 =cf. <title
              >APF</title> 6669, II</bibl>
        </person>
        <person xml:id="V2-29950">
          <sex value="1" />
          <persName type="full" key="Qemistoklh3s">Θεμιστοκλῆς</persName>
          <birth notAfter="-0459" notBefore="-0524">
            <placeName key="Phrearrhioi">Phrearrhioi</placeName>
          </birth>
          <floruit>c.524-459BC</floruit>
            <persName type="namevariant" xml:lang="el-grc">Θεμιστο<seg
                type="orth"
              >κλε3ς</seg></persName>
          <state ref="#relationship">
            <label>s. <persName xml:lang="el-grc">Νεοκλῆς I</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. (nat.) <persName
                  xml:lang="el-grc"
                >Διοκλῆς (Alopeke)</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Νεοκλῆς II</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">᾿Αρχέπτολις</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Πολύευκτος</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Κλεόφαντος</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName
                  xml:lang="el-grc"
                >Μνησιπτολέμα</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Νικομάχη</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">᾿Ιταλία</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Σύβαρις</persName></label>
          </state>
          <socecStatus key="archon_epon." notBefore="-0493" notAfter="-0492">
archon epon. — <date>493/2{BC</date></socecStatus>
          <bibl><title>Ag.</title> XXV 664-1049</bibl>
          <bibl><title>AM</title> 106 (1991) p. 151</bibl>
          <bibl><title>IG</title> II<hi rend="sup">2</hi> 1035</bibl>
          <bibl>= <title>SEG</title> XXVI 121, 33, 45</bibl>
          <bibl>&amp; <title>PA/APF</title> 6669</bibl>
          <bibl><title>RE</title> (1)</bibl>
        </person>
        <person xml:id="V2-29951" n="III">
          <sex value="1" />
          <persName type="full" key="Qemistoklh3s">Θεμιστοκλῆς</persName>
          <birth notAfter="-0401" notBefore="-0450">
            <placeName key="Phrearrhioi">Phrearrhioi</placeName>
          </birth>
          <floruit>s.v BC</floruit>
          <state ref="#relationship">
            <label>s. <persName xml:lang="el-grc">Πολίαρχος</persName></label>
          </state>
          <bibl>Paus. i 37 1 = <title>PA/APF</title> 6668</bibl>
        </person>
	</listPerson>
	<listPerson n="Cemetarians">
	  <person sex="1">
	    <age>68</age>
	    <persName>
	      <forename>Alexander</forename>
	      <surname>Miller</surname>
	    </persName>
	    <birth when="1901-11-12" />
	    <death when="1970-01-15" />
	    <nationality key="EN" />
	  </person>
	  <person sex="2">
	    <age>64</age>
	    <persName>
	      <forename>Katerina</forename>
	      <surname>Miller</surname>
	    </persName>
	    <birth when="1919-11-09" />
	    <death when="1984-08-26" />
	    <nationality key="EN" />
	  </person>
	  <person sex="2">
	    <age>29</age>
	    <persName>
	      <forename>Sophia</forename>
	      <surname>Howard</surname>
	    </persName>
	    <birth when="1823">
	      <placeName>
		<settlement>baltimore </settlement>
		<country>USA</country>
	      </placeName>
	    </birth>
	    <death when="1852-05-23">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="US" />
	  </person>
	  <person sex="1">
	    <age>0</age>
	    <persName>
	      <forename>Jessie Howard</forename>
	      <surname>Tyson</surname>
	    </persName>
	    <birth when="1862-11-27">
	      <placeName>
		<settlement>nice </settlement>
		<country>France</country>
	      </placeName>
	    </birth>
	    <death when="1863-02-24">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Itlay</country>
	      </placeName>
	    </death>
	    <nationality key="EN" />
	  </person>
	  <person sex="2">
	    <age>91</age>
	    <persName>
	      <forename>Margaret Graves</forename>
	      <surname>Mather</surname>
	    </persName>
	    <birth when="1878-10-11" />
	    <death when="1969-12-19" />
	    <nationality key="ZZ" />
	  </person>
	  <person sex="2">
	    <age>32</age>
	    <persName>
	      <forename>Esther Edith Hovison</forename>
	      <surname>Cravfvrd</surname>
	    </persName>
	    <birth when="1831-08-16">
	      <placeName>
		<country>Scotland</country>
	      </placeName>
	    </birth>
	    <death when="1864-02-25">
	      <placeName>
		<settlement>Rome</settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="GB" />
	  </person>
	  <person sex="1">
	    <age>65</age>
	    <persName>
	      <forename>Rudolf Friedrich</forename>
	      <surname>Ohle</surname>
	    </persName>
	    <birth when="1864" />
	    <death when="1929" />
	  <nationality key="ZZ" />        </person>
	  <person sex="2">
	    <age>18</age>
	    <persName>
	      <forename>Alma</forename>
	      <surname>Ohle</surname>
	    </persName>
	    <birth when="1916" />
	    <death when="1934" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>Rodolfo</forename>
	      <surname>Taube</surname>
	    </persName>
	    <birth />
	    <death when="1855" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>Eugraf</forename>
	      <surname>Taube-Maydel</surname>
	    </persName>
	    <birth />
	    <death when="1944" />
	  <nationality key="ZZ" />        </person>
	  <person sex="2">
	    <persName>
	      <forename>Mariya</forename>
	      <surname>Taube-Maydel</surname>
	    </persName>
	    <birth />
	    <death when="1951" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>Otto</forename>
	      <surname>Taube</surname>
	    </persName>
	    <birth />
	    <death when="1911" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>L.A.</forename>
	      <surname>Lindholm</surname>
	    </persName>
	    <birth when="1819">
	      <placeName>
		<settlement>stockholm </settlement>
		<country>Sweden</country>
	      </placeName>
	    </birth>
	    <death when="1854">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="SW" />
	    <occupation>painter "genremalare"</occupation>
	  </person>
	  <person sex="1">
	    <age>68</age>
	    <persName>
	      <forename>George</forename>
	      <surname>Todd</surname>
	    </persName>
	    <birth when="1844-08-05">
	      <placeName>
		<settlement>greenock </settlement>
		<country>England</country>
	      </placeName>
	    </birth>
	    <death when="1912-12-25" />
	    <nationality key="GB" />
	  </person>
	  <person sex="2">
	    <persName>
	      <forename>Fanny</forename>
	      <surname>Hunerwadel</surname>
	    </persName>
	    <birth />
	    <death when="1854" />
	    <nationality key="DE" />
	  </person>
	  <person sex="2">
	    <age>1</age>
	    <persName>
	      <forename>Maria Francisca Eleonora</forename>
	      <surname>Bunsen</surname>
	    </persName>
	    <birth when="1820-07-22">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </birth>
	    <death when="1821-07-22">
	      <placeName>
		<settlement>Albano </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="DE" />
	  </person>
	  <person sex="1">
	    <age>1</age>
	    <persName>
	      <forename>Fridericus Gulielmus Iohannis</forename>
	      <surname>Bunsen</surname>
	    </persName>
	    <birth when="1823-04-29">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </birth>
	    <death when="1823-06-20">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="DE" />
	  </person>
	</listPerson>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <p />
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<?oxygen RNGSchema="testnames.rnc" type="compact"?>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
	<title>The title</title>
      </titleStmt>
      <editionStmt>
	<p />
      </editionStmt>
      <publicationStmt>
	<p />
      </publicationStmt>
      <sourceDesc>
	<listNym n="greeks">
	  <nym xml:id="Suros">
	    <form xml:lang="el-grc">Σύρος</form>
	    <form xml:lang="el-grc-x-lgpnno">Suros</form>
	    <form xml:lang="el-grc-x-lgpn">Su1ros</form>
	    <form xml:lang="el-grc-x-perseus">*su/ros</form>
	  </nym>
	  <nym xml:id="Qemistoklhs">
	    <form xml:lang="el-grc">Θεμιστοκλῆς</form>
	    <form xml:lang="el-grc-x-lgpnno">Qemistoklhs</form>
	    <form xml:lang="el-grc-x-lgpn">Qemistoklh3s</form>
	    <form xml:lang="el-grc-x-perseus">*qemistoklh=s</form>
	  </nym>
	  <nym xml:id="Lampwn">
	    <form xml:lang="el-grc">Λάμπων</form>
	    <form xml:lang="el-grc-x-lgpnno">Lampwn</form>
	    <form xml:lang="el-grc-x-lgpn">La1mpwn</form>
	    <form xml:lang="el-grc-x-perseus">*la/mpwn</form>
	  </nym>
	  <nym xml:id="Qeodekths">
	    <form xml:lang="el-grc">Θεοδέκτης</form>
	    <form xml:lang="el-grc-x-lgpnno">Qeodekths</form>
	    <form xml:lang="el-grc-x-lgpn">Qeode1kths</form>
	    <form xml:lang="el-grc-x-perseus">*qeode/kths</form>
	  </nym>
	  <nym xml:id="Strouqwn">
	    <form xml:lang="el-grc">Στρούθων</form>
	    <form xml:lang="el-grc-x-lgpnno">Strouqwn</form>
	    <form xml:lang="el-grc-x-lgpn">Strou1qwn</form>
	    <form xml:lang="el-grc-x-perseus">*strou/qwn</form>
	  </nym>
	  <nym xml:id="Gnaqwnidhs">
	    <form xml:lang="el-grc">Γναθωνίδης</form>
         <form xml:lang="el-grc-x-lgpnno">Gnaqwnidhs</form>
	 <form xml:lang="el-grc-x-lgpn">Gnaqwni1dhs</form>
	 <form xml:lang="el-grc-x-perseus">*gnaqwni/dhs</form>
	  </nym>
	  <nym xml:id="Nigrinos">
         <form xml:lang="el-grc">Νιγρῖνος</form>
	 <form xml:lang="el-grc-x-lgpnno">Nigrinos</form>
	 <form xml:lang="el-grc-x-lgpn">Nigri3nos</form>
	 <form xml:lang="el-grc-x-perseus">*nigri=nos</form>
	  </nym>
	  <nym xml:id="Swsis">
	    <form xml:lang="el-grc">Σωσίς</form>
	    <form xml:lang="el-grc-x-lgpnno">Swsis</form>
	    <form xml:lang="el-grc-x-lgpn">Swsi1s</form>
	    <form xml:lang="el-grc-x-perseus">*swsi/s</form>
	  </nym>
	  <nym xml:id="Ermos">
	    <form xml:lang="el-grc">῞Ερμος</form>
	    <form xml:lang="el-grc-x-lgpnno">Ermos</form>
	    <form xml:lang="el-grc-x-lgpn">*E1rmos</form>
	    <form xml:lang="el-grc-x-perseus">*(/ermos</form>
	  </nym>
	  <nym xml:id="Nemeias">
	    <form xml:lang="el-grc">Νεμειάς</form>
	    <form xml:lang="el-grc-x-lgpnno">Nemeias</form>
	    <form xml:lang="el-grc-x-lgpn">Nemeia1s</form>
	    <form xml:lang="el-grc-x-perseus">*nemeia/s</form>
	  </nym>
	  <nym xml:id="Filokraths">
	    <form xml:lang="el-grc">Φιλοκράτης</form>
	    <form xml:lang="el-grc-x-lgpnno">Filokraths</form>
	    <form xml:lang="el-grc-x-lgpn">Filokra1ths</form>
	    <form xml:lang="el-grc-x-perseus">*filokra/ths</form>
	  </nym>
	</listNym>
	<listPerson n="Icelanders">
	  <person xml:id="AndVed01" sex="1" role="owner">
	    <persName xml:lang="da">Anders Sørensen Vedel</persName>
	    <birth when="1542-11-09">9 November 1542 <placeName><settlement
                  type="city"
                >Vejle</settlement><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death when="1616-02-13">13 February 1616 <placeName><settlement
                  type="city"
                >Ribe</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <occupation>Historian</occupation>
	    <bibl><ref
                target="DBL"
              >Dansk biografisk Leksikon</ref> XXV, pp. 183-92</bibl>
	  </person>
	  <person xml:id="AnkKys01" sex="1" role="binder" rend="nolist">
	    <persName xml:lang="da">Anker Kyster</persName>
	    <birth when="1864">1864</birth>
	    <death when="1939">1939</death>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book binder</occupation>
	  </person>
	  <person xml:id="AnnHan01" sex="2" role="cataloguer" rend="nolist">
	    <persName xml:lang="da">Anne Mette Hansen</persName>
	    <birth when="1959-09-30">30 September 1959</birth>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="AprBej01" sex="1" role="author">
	    <persName xml:lang="pl">Apringius de Beja</persName>
	    <persName xml:lang="la">Apringius Pacensis</persName>
	    <birth notBefore="0500" notAfter="0550">c. 525</birth>
	    <death notBefore="0550" notAfter="0600">c. 575</death>
	    <residence>
	      <placeName>
		<settlement type="city">Beja</settlement>
		<country>Portugal</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	  </person>
	  <person xml:id="ArnGis02" sex="1" role="owner">
	    <persName xml:lang="is">Árni Gíslason</persName>
	    <residence>
	      <placeName>
		<settlement type="farm">Galtardalstunga</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="ArnHak01" sex="1" role="owner">
	    <persName xml:lang="is">Árni Hákonarson</persName>
	    <birth when="1516">1516</birth>
	    <death when="1571">1571</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Lundur</settlement>
		<region type="geog">Lundarreykjadalur</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 91</bibl>
	  </person>
	  <person xml:id="ArnJon01" sex="1" role="scholar">
	    <persName xml:lang="is">Arngrímur Jónsson Vídalín</persName>
	    <persName xml:lang="la">Arngrimus Jonas</persName>
	    <birth notBefore="1568" notAfter="1568">1568</birth>
	    <death when="1648-06-27">27 June 1648</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Melur</settlement>
		<region type="geog">Miðfjörður</region>
		<region type="compass">Northern </region>
		<region type="county">Húnavatnssýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest, <foreign
                xml:lang="la"
              >Rector Officialis</foreign></occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 29-31</bibl>
	  </person>
	  <person xml:id="ArnMag01" sex="1" role="scholar">
	    <persName xml:lang="is">Árni Magnússon</persName>
	    <persName xml:lang="la">Arnas Magnæus</persName>
	    <persName xml:lang="da">Arne Magnusson</persName>
	    <birth when="1663-11-13">13 November 1663</birth>
	    <death when="1730-01-07">7 January 1730</death>
	    <residence>
	      <date from="1663" to="1680">1663-1680</date>
	      <placeName>
		<settlement type="farm">Hvammur</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1680" to="1683">1680-1683</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1683" to="1685">1683-1685</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1685" to="1686">1685-1686</date>
	      <placeName>
		<settlement type="farm">Hvammur</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1686" to="1689">1686-1689</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1689" to="1690">1689-1690</date>
	      <placeName>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1690" to="1694">1690-1694</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1694" to="1696">1694-1696</date>
	      <placeName>
		<country key="D">Germany</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1696" to="1702">1696-1702</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1702" to="1705">1702-1705</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1705" to="1706">1705-1706</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1706" to="1708">1706-1708</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1708" to="1709">1708-1709</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1709" to="1712">1709-1712</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1712" to="1730">1712-1730</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor, <foreign
                xml:lang="da"
              >Arkivsekretær</foreign> (Secretary of the Royal Archives)</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 62-63</bibl>
	    <bibl><ref
                target="DBL"
              >Dansk Biografisk Leksikon</ref> XV, pp. 230-34</bibl>
	  </person>
	  <person xml:id="AsgJon01" sex="1" role="scribe">
	    <persName xml:lang="is">Ásgeir Jónsson</persName>
	    <birth when="1657">1657</birth>
	    <death when="1707-08-27">27 July 1707</death>
	    <residence>
	      <date from="1657" to="1686">1657-1868</date>
	      <placeName>
		<settlement type="farm">Hjalli</settlement>
		<region type="geog">Ölfus</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1686" to="1688">1686-1688</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1688" to="1705">1688-1707</date>
	      <placeName>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <occupation>Scribe</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 91-92</bibl>
	  </person>
	  <person xml:id="AudBen01" sex="1" role="owner">
	    <persName xml:lang="is">Auðun Benediktsson</persName>
	    <birth when="1675">1675</birth>
	    <death when="1707">1707</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Borg á Mýrum</settlement>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 106-107</bibl>
	  </person>
	  <person xml:id="BenMon01" sex="1" role="owner">
	    <persName xml:lang="es">Benito Arias Montano</persName>
	    <birth notBefore="1527" notAfter="1527">1527</birth>
	    <death notBefore="1598" notAfter="1598">1598</death>
	    <residence>
	      <placeName>
		<country key="ES">Spain</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="BirDal01" sex="2" role="binder" rend="nolist">
	    <persName xml:lang="da">Birgitte Dall</persName>
	    <birth notBefore="1912" notAfter="1912">1912</birth>
	    <death notBefore="1989" notAfter="1989">1989</death>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book conservator</occupation>
	  </person>
	  <person xml:id="BjaPet01" sex="1" role="owner">
	    <persName xml:lang="is">Bjarni Pétursson</persName>
	    <birth notBefore="1681" notAfter="1681">1681</birth>
	    <death notBefore="1768-04-15" notAfter="1768-04-15">15 April 1768</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Staðarhóll</settlement>
		<region type="parish">Saurbæjarhreppur</region>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Sýslumaður</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 188</bibl>
	  </person>
	  <person xml:id="Bje01" sex="1" role="scholar" rend="nolist">
	    <persName xml:lang="da">Hans Christensen Bjerg</persName>
	    <occupation
            >Archivist at The Danish National Archives (Rigsarkivet)</occupation>
	  </person>
	  <person xml:id="BjoMag02" sex="1" role="owner">
	    <persName xml:lang="is">Björn Magnússon</persName>
	    <birth notBefore="1623" notAfter="1623">1623</birth>
	    <death notBefore="1697" notAfter="1697">1697</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Munkaþverá</settlement>
		<region type="parish">Öngulstaðahreppur</region>
		<region type="county">Eyjafjarðarsýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I. pp. 235-236</bibl>
	  </person>
	  <person xml:id="BonFis01" sex="1" role="scholar">
	    <persName xml:lang="la">Bonifatius Fischer</persName>
	    <birth notBefore="1915" notAfter="1915">20 August 1915</birth>
	    <death notBefore="1997" notAfter="1997">19 April 1997</death>
	    <residence>
	      <placeName>
		<settlement type="city">Beuron</settlement>
		<country key="D">Germany</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="BrySve01" sex="1" role="scholar">
	    <persName xml:lang="is">Brynjólfur Sveinsson</persName>
	    <persName xml:lang="la">Lupus loricatus</persName>
	    <birth
              notBefore="1605-09-14"
              notAfter="1605-09-14"
            >14 September 1605</birth>
	    <death notBefore="1675-08-05" notAfter="1675-08-05">5 August 1675</death>
	    <residence>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, pp. 286-287</bibl>
	  </person>
	  <person xml:id="BryThor01" sex="1" role="owner">
	    <persName xml:lang="is">Brynjólfur Þórðarson</persName>
	    <persName xml:lang="is">Brynjólfur Thorlacius</persName>
	    <persName xml:lang="la">Brynulfus Theodori</persName>
	    <birth
              notBefore="1681-09-28"
              notAfter="1681-09-28"
            >28 September 1681</birth>
	    <death notBefore="1762-11-01" notAfter="1762-11-01">1 November 1762</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Hlíðarendi</settlement>
		<region type="parish">Fljótshlíðarhreppur</region>
		<region type="county">Rangárvallasýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 288</bibl>
	  </person>
	  <person xml:id="BusSke01" sex="1" role="relative">
	    <persName xml:lang="da">Busk Skenk</persName>
	    <death notBefore="1551" notAfter="1551">1551</death>
	    <residence>
	      <placeName>
		<region type="geog">Fyn</region>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Lord of Brudager and Rygaard</occupation>
	  </person>
	  <person xml:id="CarLun01" sex="1" role="binder" rend="nolist">
	    <persName xml:lang="da">Carl Lund</persName>
	  </person>
	  <person xml:id="ClaUrn01" sex="1" role="relative">
	    <persName xml:lang="da">Claus Urne</persName>
	    <death notBefore="1531" notAfter="1531">1531</death>
	    <residence>
	      <placeName>
		<region type="geog">Fyn</region>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Lord of Hindemae</occupation>
	  </person>
	  <person xml:id="EggBjo01" sex="1" role="owner">
	    <persName xml:lang="is">Eggert Björnsson</persName>
	    <birth notBefore="1612" notAfter="1612">1612</birth>
	    <death notBefore="1681-06-14" notAfter="1681-06-14">14 June 1681</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Skarð</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 314</bibl>
	  </person>
	  <person xml:id="EinOdd01" sex="1" role="owner">
	    <persName xml:lang="is">Einar Oddsson</persName>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <note>Sýslumaður for Húnavatnssýsla 1495-1510.</note>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> I, p. 377</bibl>
	  </person>
	  <person xml:id="EvaWed01" sex="2" role="cataloguer" rend="nolist">
	    <persName xml:lang="da">Eva Wedervang-Jensen</persName>
	    <birth notBefore="1974-03-26" notAfter="1974-03-26">26 March 1974</birth>
	    <residence>
	      <placeName>
		<settlement type="city">København</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="FinJon02" sex="1" role="scholar">
	    <persName xml:lang="is">Finnur Jónsson</persName>
	    <birth notBefore="1858-05-29" notAfter="1858-05-29">29 May 1858</birth>
	    <death notBefore="1934-03-30" notAfter="1934-03-30">30 March 1934</death>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 12-13</bibl>
	  </person>
	  <person xml:id="FreRos01" sex="1" role="owner">
	    <persName xml:lang="da">Frederik Rostgaard</persName>
	    <birth
              notBefore="1671-08-30"
              notAfter="1671-08-30"
            >30 August 1671 <placeName><settlement
                  type="manor"
                >Krogerup, near Humlebæk</settlement><region
                  type="geog"
                >Zealand</region><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death notBefore="1745-04-25" notAfter="1745-04-25">25 April 1745 <placeName
              ><settlement type="manor">Krogerup</settlement><region
                  type="geog"
                >Zealand</region><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <bibl><ref
                target="DBL"
              >Dansk biografisk Leksikon</ref> XX, pp. 189-93</bibl>
	  </person>
	  <person xml:id="GisMag03" sex="1" role="correspondent author owner">
	    <persName xml:lang="is">Gísli Magnússon</persName>
	    <birth notBefore="1621" notAfter="1621">1621</birth>
	    <death notBefore="1696-06-04" notAfter="1696-06-04">4 June 1696</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Hlíðarendi</settlement>
		<region type="county">Rangárvallasýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 67-68</bibl>
	  </person>
	  <person xml:id="GisThor03" sex="1" role="owner">
	    <persName xml:lang="is">Gísli Þórðarson</persName>
	    <birth notBefore="1545" notAfter="1545">1545</birth>
	    <death notBefore="1619" notAfter="1619">1619</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 82-83</bibl>
	  </person>
	  <person xml:id="GudHak02" sex="2" role="owner">
	    <persName xml:lang="is">Guðrún Hákonardóttir</persName>
	    <birth notBefore="1659" notAfter="1659">1659</birth>
	    <death notBefore="1745" notAfter="1745">1745</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Sólheimar</settlement>
		<region type="county">Skaftafellssýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref
                target="IsAev"
              >Íslenzkar æviskrár</ref> IV, pp. 105-106 [Páll Ámundason yngsti]</bibl>
	  </person>
	  <person xml:id="GudJon08" sex="1" role="undetermined">
	    <persName xml:lang="is">Guðmundur Jónsson</persName>
	    <persName xml:lang="is">Guðmundur Skagfjörð</persName>
	    <birth notBefore="1758-10-28" notAfter="1758-10-28">28 October 1758</birth>
	    <death
              notBefore="1844-09-17"
              notAfter="1844-09-17"
            >17 September 1844</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Leirárgarðar</settlement>
		<region type="compass">Southern</region>
		<region type="county">Borgarfjarðarsýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Printer</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 182</bibl>
	  </person>
	  <person xml:id="GudSte03" sex="2" role="owner">
	    <persName xml:lang="is">Guðríður Stefánsdóttir</persName>
	    <birth notBefore="1639" notAfter="1639">1639</birth>
	    <death notBefore="1728-02-14" notAfter="1728-02-14">14 February 1728</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Húsafell</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref
                target="IsAev"
              >Íslenzkar æviskrár</ref> II, pp. 334-335 [Helgi Grímsson]</bibl>
	  </person>
	  <person xml:id="GudThor01" sex="1" role="owner">
	    <persName xml:lang="is">Guðbrandur Þorláksson</persName>
	    <birth notBefore="1541" notAfter="1542">1541 or 1542</birth>
	    <death notBefore="1627-07-20" notAfter="1627-07-20">20 July 1627</death>
	    <residence>
	      <placeName>
		<settlement type="institution">Hólar</settlement>
		<region type="county">Skagafjarðarsýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 114-115</bibl>
	  </person>
	  <person xml:id="GudVig01" sex="1" role="scholar">
	    <persName xml:lang="is">Guðbrandur Vigfússon</persName>
	    <birth notBefore="1827-03-13" notAfter="1827-03-13">13 March 1827</birth>
	    <death notBefore="1899-01-31" notAfter="1899-01-31">31 January 1899</death>
	    <residence>
	      <placeName>
		<settlement type="city">Oxford</settlement>
		<country key="UK">United Kingdom</country>
	      </placeName>
	    </residence>
	    <occupation>Scholar</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 114</bibl>
	  </person>
	  <person xml:id="HakArn01" sex="1" role="owner">
	    <persName xml:lang="is">Hákon Árnason</persName>
	    <birth notBefore="1620" notAfter="1630">1620s</birth>
	    <death notBefore="1699" notAfter="1699">1699</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Vatnshorn</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 230</bibl>
	    <bibl><ref target="Lrmt">Lögréttumannatal</ref> pp. 209-210</bibl>
	  </person>
	  <person xml:id="HalHal02" sex="1" role="owner">
	    <persName xml:lang="is">Hallur Hallvarðsson</persName>
	    <birth
              notBefore="1520"
              notAfter="1560"
            >The middle of the sixteenth century</birth>
	    <death notBefore="1618" notAfter="1618">1618</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Bjarnarnes</settlement>
		<region type="county">Skaftafellssýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 298</bibl>
	  </person>
	  <person xml:id="HalJon02" sex="1" role="marginal owner scribe">
	    <persName xml:lang="is">Halldór Jónsson</persName>
	    <birth notBefore="1626" notAfter="1626">1626</birth>
	    <death notBefore="1704-05-15" notAfter="1704-05-15">15 May 1704</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Reykholt</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 259-260</bibl>
	    <note
            >A Halldór Jónsson signed a note in AM 170 fol. certifying the ownership of Þorleifur Kláusson. It is uncertain, whether this  Halldór Jónsson is identical with the priest Halldór Jónsson, but the priest and Þorleifur both were residents at Skálholt at the same time, and therefore, undoubtedly, were acquainted.</note>
	    <note>Possibly the correspondent Halthorus Jonæus (AM 1058 4to V).</note>
	  </person>
	  <person xml:id="HanBjo01" sex="1" role="owner">
	    <persName xml:lang="is">Hannes Björnsson</persName>
	    <birth notBefore="1631" notAfter="1631">1631</birth>
	    <death notBefore="1704" notAfter="1704">1704</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Saurbær</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 305-306</bibl>
	  </person>
	  <person xml:id="HanHal01" sex="1" role="owner">
	    <persName xml:lang="is">Hannes Halldórsson</persName>
	    <birth notBefore="1668-02-04" notAfter="1668-02-04">4 February 1668</birth>
	    <death notBefore="1731-11-30" notAfter="1731-11-30">30 November 1731</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Reykholt</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, p. 313</bibl>
	  </person>
	  <person xml:id="HanOla01" sex="1" role="marginal">
	    <persName xml:lang="is">Hannes Ólafsson</persName>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="HelGri01" sex="1" role="scribe author">
	    <persName xml:lang="is">Helgi Grímsson</persName>
	    <birth notBefore="1622" notAfter="1622">1622</birth>
	    <death notBefore="1691-08-02" notAfter="1691-08-02">2 August 1691</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Húsafell</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> II, pp. 334-335</bibl>
	  </person>
	  <person xml:id="HjaJon01" sex="1" role="owner">
	    <persName xml:lang="is">Hjalti Jónsson</persName>
	    <birth notBefore="1600" notAfter="1700">1600-1700</birth>
	    <death notBefore="1700" notAfter="1800">1700-1800</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Meðalnes</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="HogThor01" sex="1" role="owner">
	    <persName xml:lang="is">Högni Þorleifsson</persName>
	    <birth notBefore="1590" notAfter="1610">c. 1600</birth>
	    <death notBefore="1627" notAfter="1710">After 1663</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Stórabakka</settlement>
		<region type="county">Múlasýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="HolPar01" sex="1" role="owner marginal">
	    <persName xml:lang="da">Holger Parsberg</persName>
	    <persName xml:lang="la">Oligerus Parsberg</persName>
	    <birth
              notBefore="1636-08-31"
              notAfter="1636-08-31"
            >31 August 1636 <placeName><settlement
                  type="farm"
                >Eskjær</settlement><settlement
                  type="village"
                >Salling</settlement><region
                  type="geog"
                >Jutland</region><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death notBefore="1692-05-03" notAfter="1692-05-03">3 May 1692 <placeName
              ><settlement type="city">Copenhagen</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <occupation>High Court judge, Titular Councillor of State (<foreign
                xml:lang="da"
              >Etatsråd</foreign>)</occupation>
	    <bibl><ref
                target="DanBioLex"
              >Dansk biografisk Lexikon</ref> XII, p. 548</bibl>
	  </person>
	  <person xml:id="HreBen01" sex="1" role="scholar">
	    <persName xml:lang="is">Hreinn Benediktsson</persName>
	    <birth notBefore="1928" notAfter="1928">10 October 1928</birth>
	    <death notBefore="2005" notAfter="2005">7 January 2005</death>
	    <residence>
	      <placeName>
		<settlement type="city">Reykjavík</settlement>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="IanKir01" sex="1" role="scholar">
	    <persName xml:lang="en">Ian J. Kirby</persName>
	  </person>
	  <person xml:id="IllVig02" sex="1" role="undetermined">
	    <persName xml:lang="is">Illugi Vigfússon</persName>
	    <birth notBefore="1560" notAfter="1580">c. 1570</birth>
	    <death notBefore="1634" notAfter="1634">1634</death>
	    <note>AM 325 II 4to</note>
	  </person>
	  <person xml:id="IngDon01" sex="2" role="scholar" rend="nolist">
	    <persName xml:lang="da">Inger Dons</persName>
	  </person>
	  <person xml:id="IveJen01" sex="1" role="owner">
	    <persName xml:lang="no">Iver Jensen Jernskæg</persName>
	    <birth notBefore="1500" notAfter="1510">c. 1505</birth>
	    <death notBefore="1570" notAfter="1570">1570</death>
	    <occupation>Lord of Oddenstrup and Fritsø, <foreign
                xml:lang="da"
              >lensmand</foreign> of Bratsberg</occupation>
	  </person>
	  <person xml:id="JenRos01" sex="1" role="owner">
	    <persName xml:lang="da">Jens Rosenkrantz</persName>
	    <birth notBefore="1640-12-28" notAfter="1640-12-28">18 December 1640</birth>
	    <death
              notBefore="1695-01-13"
              notAfter="1695-01-13"
            >13 January 1695 <placeName><settlement
                  type="city"
                >København</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Titular Councillor of State (<foreign
                xml:lang="da"
              >Etatsråd</foreign>)</occupation>
	    <bibl><ref
                target="DanBioLex"
              >Dansk biografisk Lexikon</ref> XIV, p. 250</bibl>
	  </person>
	  <person xml:id="JesFri01" sex="1" role="relative">
	    <persName xml:lang="da">Jesper Friis</persName>
	    <birth notBefore="1436" notAfter="1436">1436</birth>
	    <death notBefore="1504" notAfter="1504">1504</death>
	    <residence>
	      <placeName>
		<region type="geog">Fyn</region>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Lord of Lundby and Hesselager</occupation>
	  </person>
	  <person xml:id="JonAda01" sex="1" role="cataloguer" rend="nolist">
	    <persName xml:lang="en">Jonathan Adams</persName>
	    <birth
              notBefore="1971-12-19"
              notAfter="1971-12-19"
            >19 December 1971 <placeName><settlement
                  type="city"
                >Weymouth</settlement><country
                  key="UK"
                >United Kingdom</country></placeName></birth>
	    <residence>
	      <placeName>
		<settlement type="city">København</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="JonErl01" sex="1" role="scribe">
	    <persName xml:lang="is">Jón Erlendsson</persName>
	    <birth notBefore="1600" notAfter="1610">1600-1610</birth>
	    <death notBefore="1672-08" notAfter="1672-08">August 1672</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Villingaholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, pp. 105-106</bibl>
	  </person>
	  <person xml:id="JonHak01" sex="1" role="scribe">
	    <persName xml:lang="is">Jón Hákonarson</persName>
	    <birth notBefore="1658" notAfter="1658">1658</birth>
	    <death notBefore="1748" notAfter="1748">1748</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Vatnshorn</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Farmer</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 140</bibl>
	  </person>
	  <person xml:id="JonHak02" sex="1" role="owner">
	    <persName xml:lang="is">Jón Hákonarson</persName>
	    <birth notBefore="1340" notAfter="1360">c. 1350</birth>
	    <death notBefore="1400" notAfter="1420">c. 1410</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Víðidalstunga</settlement>
		<region type="county">Húnavatnssýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Farmer, chieftain</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 140</bibl>
	  </person>
	  <person xml:id="JonHel03" sex="1" role="scholar">
	    <persName xml:lang="is">Jón Helgason</persName>
	    <birth notBefore="1899" notAfter="1899">1899</birth>
	    <death notBefore="1986" notAfter="1986">1986</death>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="JonLou01" sex="2" role="scholar">
	    <persName xml:lang="da">Jonna Louis-Jensen</persName>
	    <birth notBefore="1936" notAfter="1936">21 October 1936</birth>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="JonMag01" sex="1" role="owner">
	    <persName xml:lang="is">Jón Magnússon</persName>
	    <birth notBefore="1600" notAfter="1675">Between 1600 and 1675</birth>
	    <death notBefore="1700" notAfter="1775">Between 1700 and 1775</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <note>AM 407 4to.</note>
	  </person>
	  <person xml:id="JonMar01" sex="1" role="marginal">
	    <persName xml:lang="is">Jón Marteinsson</persName>
	    <birth notBefore="1600" notAfter="1600">1600</birth>
	    <death notBefore="1700" notAfter="1700">1700</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <note>AM 75 a fol.</note>
	  </person>
	  <person xml:id="JonSte01" sex="1" role="owner">
	    <persName xml:lang="is">Jón Steindórsson</persName>
	    <persName xml:lang="is">Jón Steinþórsson</persName>
	    <birth notBefore="1609" notAfter="1609">1609</birth>
	    <death notBefore="1672-02-18" notAfter="1672-02-18">18 February 1672</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Knörr</settlement>
		<region type="county">Snæfellsnessýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 279</bibl>
	    <note>Possibly scribe of AM 252 4to.</note>
	  </person>
	  <person xml:id="JonThor12" sex="1" role="scribe">
	    <persName xml:lang="is">Jón Þorláksson</persName>
	    <birth notBefore="1643" notAfter="1643">1643</birth>
	    <death notBefore="1712" notAfter="1712">1712</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Berunes</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 315</bibl>
	  </person>
	  <person xml:id="KarNie01" sex="1" role="scholar" rend="nolist">
	    <persName xml:lang="da">Karl Martin Nielsen</persName>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="KirWol01" sex="2" role="scholar">
	    <persName xml:lang="da">Kirsten Wolf</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Madison</settlement>
		<region type="state">Wisconsin</region>
		<country key="USA">USA</country>
	      </placeName>
	    </residence>
	    <occupation>Professor</occupation>
	  </person>
	  <person xml:id="KriKal01" sex="1" role="scholar">
	    <persName xml:lang="da">Kristian Peter Erasmus Kålund</persName>
	    <birth
              notBefore="1844-08-19"
              notAfter="1844-08-19"
            >19 August 1844 <placeName><settlement
                  type="village"
                >Søllested</settlement><region
                  type="geog"
                >Lolland</region><country
                  key="DK"
                >Danmark</country></placeName></birth>
	    <death notBefore="1919-07-04" notAfter="1919-07-04">4 July 1919 <placeName
              ><settlement type="city">Frederiksberg</settlement><country
                  key="DK"
                >Danmark</country></placeName></death>
	    <occupation>Librarian, scholar</occupation>
	    <bibl><ref
                target="DBL"
              >Dansk Biografisk Leksikon</ref> XII, pp. 273-275</bibl>
	  </person>
	  <person xml:id="MagAra01" sex="1" role="owner">
	    <persName xml:lang="is">Magnús Arason</persName>
	    <birth notBefore="1684" notAfter="1684">1684</birth>
	    <death notBefore="1728-01-19" notAfter="1728-01-19">19 January 1728</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <placeName>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Captain</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, pp. 405-406</bibl>
	    <bibl><ref target="MT1703">Manntal á Íslandi árið 1703</ref> p. 543</bibl>
	  </person>
	  <person xml:id="MagBjo03" sex="1" role="owner">
	    <persName xml:lang="is">Magnús Björnsson</persName>
	    <birth notBefore="1595" notAfter="1595">1595</birth>
	    <death notBefore="1662-12-06" notAfter="1662-12-06">6 December 1662</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Munkaþverárklaustur</settlement>
		<region type="county">Eyjafjarðarsýsla</region>
		<region type="compass">Northern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 411</bibl>
	  </person>
	  <person xml:id="MagMag01" sex="1" role="owner">
	    <persName xml:lang="is">Magnús Magnússon</persName>
	    <birth notBefore="1686" notAfter="1686">1686</birth>
	    <death notBefore="1703" notAfter="1730">Between 1703 and 1730</death>
	    <residence>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref target="MT1703">Manntal á Íslandi árið 1703</ref> p. 236</bibl>
	    <bibl><ref target="Lrmt">Lögréttumannatal</ref> p. 362</bibl>
	    <note
            >AM 63 8vo: When seventeen years old, Magnús was living at his parents' farm, Bassastaðir, in Strandasýsla. Árni Magnússon acquired the manuscript after Magnús' death, so he must have passed it on some time before 1730.</note>
	  </person>
	  <person xml:id="MagMag04" sex="1" role="scribe">
	    <persName xml:lang="is">Magnús Magnússon</persName>
	    <birth notBefore="1669" notAfter="1669">1669</birth>
	    <death notBefore="1720-04" notAfter="1720-04">April 1720</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Hvammur</settlement>
		<region type="county">Dalasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 443</bibl>
	  </person>
	  <person xml:id="MagThor04" sex="1" role="scribe">
	    <persName xml:lang="is">Magnúss Þórhallsson</persName>
	    <occupation>Priest</occupation>
	    <note>One of the two scribes of Flateyarbók</note>
	  </person>
	  <person xml:id="MarEin01" sex="1" role="undetermined">
	    <persName xml:lang="is">Marteinn Einarsson</persName>
	    <birth notBefore="1475" notAfter="1515">c. 1500</birth>
	    <death notBefore="1576" notAfter="1576">1576</death>
	    <residence>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, pp. 476-477</bibl>
	  </person>
	  <person xml:id="MarGud01" sex="2" role="relative">
	    <persName xml:lang="is">Margrét Guðmundardóttir</persName>
	    <note>Wife of <name
                type="person"
                key="ThorJon08"
              >Þorgeir Jónsson</name></note>
	  </person>
	  <person xml:id="MarLun01" sex="2" role="conservator" rend="nolist">
	    <persName xml:lang="da">Marianne Lund Pedersen</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book conservator</occupation>
	  </person>
	  <person xml:id="MarOve01" sex="2" role="scholar">
	    <persName xml:lang="da">Mariane Overgaard</persName>
	    <birth notBefore="1941-12-14" notAfter="1941-12-14">17 December 1941</birth>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="MatDri01" sex="1" role="cataloguer" rend="nolist">
	    <persName xml:lang="en">Matthew James Driscoll</persName>
	    <birth notBefore="1954-05-15" notAfter="1954-05-15">15 May 1954</birth>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="MatTve01" sex="1" role="scholar">
	    <persName xml:lang="no">Mattias Tveitane</persName>
	    <birth notBefore="1927" notAfter="1927">1927</birth>
	    <death notBefore="1985" notAfter="1985">1985</death>
	    <residence>
	      <placeName>
		<settlement type="city">Bergen</settlement>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="MetJak01" sex="2" role="conservator" rend="nolist">
	    <persName xml:lang="da">Mette Jakobsen</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Book conservator</occupation>
	  </person>
	  <person xml:id="MetPou01" sex="2" role="scholar" rend="nolist">
	    <persName xml:lang="da">Mette Poulsen</persName>
	    <residence>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="NikOdd01" sex="1" role="annotator">
	    <persName xml:lang="is">Nikulás Oddsson</persName>
	    <birth notBefore="1555" notAfter="1555">1555</birth>
	    <death notBefore="1621" notAfter="1641">c. 1631</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Kjallaksstaðir</settlement>
		<region type="county">Dalasýsla</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <placeName>
		<settlement type="farm">Brekkubær</settlement>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> III, p. 491</bibl>
	  </person>
	  <person xml:id="OluNie01" sex="1" role="owner">
	    <persName xml:lang="da">Oluf Nielssøn</persName>
	  </person>
	  <person xml:id="OgmOgm01" sex="1" role="scribe">
	    <persName xml:lang="is">Ögmundur Ögmundsson</persName>
	  </person>
	  <person xml:id="OttFri01" sex="1" role="owner">
	    <persName xml:lang="da">Friis, Otto</persName>
	    <residence>
	      <placeName>
		<settlement type="village">Salling</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="Ovi01" sex="1" role="poet">
	    <persName xml:lang="la">Ovid</persName>
	    <persName xml:lang="la">Publus Ovidius Naso</persName>
	    <birth
              notBefore="-0043-03-20"
              notAfter="-0043-03-20"
            >20 March 43 BC <placeName><settlement
                  type="city"
                >Sulmona</settlement><country
                  key="IT"
                >Italy</country></placeName></birth>
	    <death notBefore="0017" notAfter="0018">17 or 18 AD <placeName><settlement
                  type="city"
                >Tomis (Constanta)</settlement><country
                  key="RO"
                >Romania</country></placeName></death>
	  </person>
	  <person xml:id="PalAmu01" sex="1" role="owner">
	    <persName xml:lang="is">Páll Ámundason (elsti)</persName>
	    <birth notBefore="1642" notAfter="1642">1642</birth>
	    <death notBefore="1709" notAfter="1709">1709</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Kolfreyjustaður</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 105</bibl>
	    <note>AM 466 fol., AM 144 4to, Rask 68.</note>
	  </person>
	  <person xml:id="PalAmu02" sex="1" role="owner">
	    <persName xml:lang="is">Páll Ámundason (yngsti)</persName>
	    <birth notBefore="1659" notAfter="1659">1659</birth>
	    <death notBefore="1703" notAfter="1703">1703</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Sólheimar</settlement>
		<region type="geog">Mýrdalur</region>
		<region type="county">Skaftafellssýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, pp. 105-106</bibl>
	    <note>AM 66 fol.</note>
	  </person>
	  <person xml:id="PalHal02" sex="1" role="poet">
	    <persName xml:lang="is">Páll Hallsson</persName>
	    <persName xml:lang="la">Paulus Hallerius</persName>
	    <birth notBefore="1620" notAfter="1630">1620-1630</birth>
	    <death notBefore="1663" notAfter="1663">1663</death>
	    <residence>
	      <placeName>
		<settlement type="city">Ringsted</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 120</bibl>
	    <note>AM 1031 4to, AM 421 12mo (?).</note>
	  </person>
	  <person xml:id="PalJonVid01" sex="1" role="owner">
	    <persName xml:lang="is">Páll Jónsson Vídalín</persName>
	    <birth notBefore="1767" notAfter="1767">1767</birth>
	    <death notBefore="1727-07-18" notAfter="1727-07-18">18 July 1727</death>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="PedLaa01" sex="1" role="scholar">
	    <persName xml:lang="da">Peder Laale</persName>
	    <birth notBefore="1300" notAfter="1350">1300-tallets første halvdel</birth>
	    <death notBefore="1350" notAfter="1400">1300-tallets anden halvdel</death>
	  </person>
	  <person xml:id="PerRaev01" sex="1" role="poet">
	    <persName xml:lang="da">Ræv Lille, Per</persName>
	    <persName xml:lang="da">Per Reff Lyllæ</persName>
	    <occupation>Monk?</occupation>
	    <bibl><ref target="DBL">Dansk biografisk Leksikon</ref> XX, p. 377</bibl>
	  </person>
	  <person xml:id="PetFoo01" sex="1" role="scholar">
	    <persName xml:lang="en">Peter Foote</persName>
	    <birth notBefore="1924" notAfter="1924">1924</birth>
	    <residence>
	      <placeName>
		<settlement type="city">London</settlement>
		<country key="UK">United Kingdom</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="ProLav01" sex="1" role="owner">
	    <persName xml:lang="no">Pros Lavritssøn</persName>
	    <residence>
	      <placeName>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	  </person>
	  <person xml:id="SigBjo01" sex="1" role="owner">
	    <persName xml:lang="is">Sigurður Björnsson</persName>
	    <birth notBefore="1643-02-01" notAfter="1643-02-01">1 February 1643</birth>
	    <death notBefore="1723-09-03" notAfter="1723-09-03">3 September 1723</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Saurbær</settlement>
		<region type="county">Kjósarsýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, pp. 212-213</bibl>
	  </person>
	  <person xml:id="SigJon09" sex="1" role="owner">
	    <persName xml:lang="is">Sigurður Jónsson</persName>
	    <birth notBefore="1618" notAfter="1618">1618</birth>
	    <death notBefore="1677-03-04" notAfter="1677-03-04">4 March 1677</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Einarsnes</settlement>
		<region type="county">Mýrasýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögmaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 233</bibl>
	  </person>
	  <person xml:id="SnoStu01" sex="1" role="author">
	    <persName xml:lang="is">Snorri Sturluson</persName>
	    <birth notBefore="1178" notAfter="1178">1178</birth>
	    <death
              notBefore="1241-09-23"
              notAfter="1241-09-23"
            >23 September 1241</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Borg</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>
	      <foreign xml:lang="is">Lögsögumaður</foreign>
	    </occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, p. 306</bibl>
	  </person>
	  <person xml:id="SteGis01" sex="1" role="owner">
	    <persName xml:lang="is">Steindór Gíslason</persName>
	  </person>
	  <person xml:id="SteJon03" sex="1" role="owner">
	    <persName xml:lang="is">Steinn Jónsson</persName>
	    <birth notBefore="1660-08-30" notAfter="1660-08-30">30 August 1660</birth>
	    <death notBefore="1739-12-03" notAfter="1739-12-03">3 December 1739</death>
	    <occupation>Bishop</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> IV, pp. 351-52</bibl>
	  </person>
	  <person xml:id="SteKar01" sex="1" role="scholar">
	    <persName xml:lang="is">Stefán Karlsson</persName>
	    <birth notBefore="1928-12-02" notAfter="1928-12-02">2 December 1928</birth>
	    <occupation>Scholar</occupation>
	  </person>
	  <person
            xml:id="ThoBar01"
            sex="1"
            role="owner loaner correspondent official annotator"
          >
	    <persName xml:lang="da">Thomas Bartholin</persName>
	    <birth notBefore="1659-03-29" notAfter="1659-03-29">29 March 1659 <placeName
              ><settlement type="city">Roskilde</settlement><country
                  key="DK"
                >Denmark</country></placeName></birth>
	    <death
              notBefore="1690-11-05"
              notAfter="1690-11-05"
            >5 November 1690 <placeName><settlement
                  type="city"
                >Copenhagen</settlement><country
                  key="DK"
                >Denmark</country></placeName></death>
	    <occupation>Antiquarian</occupation>
	    <bibl><ref
                target="DBL"
              >Dansk Biografisk Leksikon</ref> II, pp. 214-16</bibl>
	  </person>
	  <person xml:id="ThoCar01" sex="1" role="scholar">
	    <persName xml:lang="sw">Thorsten Carlsson</persName>
	  </person>
	  <person xml:id="ThorArn03" sex="1" role="owner">
	    <persName xml:lang="is">Þorleifur Árnason</persName>
	  </person>
	  <person xml:id="ThorArn04" sex="1" role="addressee">
	    <persName xml:lang="is">Þórður Árnason</persName>
	  </person>
	  <person xml:id="ThorEin01" sex="1" role="owner">
	    <persName xml:lang="is">Þorleifur Einarsson</persName>
	    <death notBefore="1627" notAfter="1700">after 1627</death>
	    <occupation>
	      <foreign xml:lang="is">Lögréttumaður</foreign>
	    </occupation>
	  </person>
	  <person xml:id="ThorHel01" sex="1" role="scholar">
	    <persName xml:lang="is">Þorsteinn Helgason</persName>
	    <birth notBefore="1806-02-12" notAfter="1806-02-12">12 February 1806</birth>
	    <death notBefore="1839-03-07" notAfter="1839-03-07">7 March 1839</death>
	    <occupation>Priest</occupation>
	  </person>
	  <person xml:id="ThorIll01" sex="1" role="undetermined">
	    <persName xml:lang="is">Þorbergur Illugason</persName>
	  </person>
	  <person xml:id="ThorIll02" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Illugason</persName>
	  </person>
	  <person xml:id="ThorJon06" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Jónsson</persName>
	    <birth notBefore="1599" notAfter="1619">c. 1609</birth>
	    <death notBefore="1670-10-27" notAfter="1670-10-27">27 October 1670</death>
	    <occupation>Priest</occupation>
	  </person>
	  <person xml:id="ThorJon07" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Jónsson</persName>
	    <birth notBefore="1672" notAfter="1672">1672</birth>
	    <death notBefore="1720-08-21" notAfter="1720-08-21">21 August 1720</death>
	    <occupation>Priest</occupation>
	  </person>
	  <person xml:id="ThorJon08" sex="1" role="owner">
	    <persName xml:lang="is">Þorgeir Jónsson</persName>
	    <birth notBefore="1651" notAfter="1671">c. 1661</birth>
	    <death notBefore="1742" notAfter="1742">1742</death>
	  </person>
	  <person xml:id="ThorJon12" sex="1" role="undetermined">
	    <persName xml:lang="is">Þorsteinn Jónsson</persName>
	    <birth notBefore="1620" notAfter="1622">c. 1621</birth>
	    <death notBefore="1699" notAfter="1699">1699</death>
	    <residence>
	      <date from="1672" to="1682">1672-1682</date>
	      <placeName>
		<settlement type="farm">Eiðar</settlement>
		<region type="county">S-Múl.</region>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1682" to="1699">1682-1699</date>
	      <placeName>
		<settlement type="farm">Gilsárteigur</settlement>
		<region type="parish">Fljótsdalshérað</region>
		<region type="county">S-Múl.</region>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsAev">Íslenzkar æviskrár</ref> V, p. 213</bibl>
	  </person>
	  <person xml:id="ThorMag11" sex="1" role="owner">
	    <persName xml:lang="is">Þorvarður Magnússon</persName>
	    <birth notBefore="1623" notAfter="1623">1623</birth>
	    <death notBefore="1684" notAfter="1684">1684</death>
	    <residence>
	      <placeName>
		<settlement type="farm">Bær</settlement>
		<region type="county">Borgarfjarðarsýsla</region>
		<region type="compass">Western</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <bibl><ref target="IsArt">Íslenzkar ártíðarskrár</ref>, pp. 196, 208</bibl>
	  </person>
	  <person xml:id="ThorSte02" sex="1" role="owner">
	    <persName xml:lang="is">Þorvaldur Stefánsson</persName>
	    <birth notBefore="1666" notAfter="1666">1666</birth>
	    <death notBefore="1749" notAfter="1749">1749</death>
	    <residence>
	      <date from="1700" to="1710">1700-1710</date>
	      <placeName>
		<settlement type="farm">Gilsárteigur</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1710" to="1749">1710-1749</date>
	      <placeName>
		<settlement type="farm">Hof i Vopnafirði</settlement>
		<region type="county">Múlasýsla</region>
		<region type="compass">Eastern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Priest</occupation>
	    <bibl><ref target="IsArt">Íslenzkar ártíðarskrár</ref> V, pp. 247</bibl>
	  </person>
	  <person xml:id="ThorThor05" sex="1" role="owner">
	    <persName xml:lang="is">Þórður Þorláksson</persName>
	    <persName xml:lang="la">Thorlacius</persName>
	    <birth notBefore="1637-09-14" notAfter="1637-09-14">14 August 1637</birth>
	    <death notBefore="1697-03-16" notAfter="1697-03-16">3 March 1697</death>
	    <residence>
	      <date from="1654" to="1697">1654-97</date>
	      <placeName>
		<settlement type="institution">Skálholt</settlement>
		<region type="county">Árnessýsla</region>
		<region type="compass">Southern</region>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <occupation>Bishop</occupation>
	  </person>
	  <person xml:id="ThorThor09" sex="1" role="owner">
	    <persName xml:lang="is">Þorlákur Þórðarson</persName>
	    <birth notBefore="1675-05-02" notAfter="1675-05-02">2 May 1675</birth>
	    <death notBefore="1697-11-04" notAfter="1697-11-04">4 November 1697</death>
	    <occupation>Rektor</occupation>
	  </person>
	  <person xml:id="ThorTor01" sex="1" role="owner scholar reporter marginal">
	    <persName xml:lang="is">Þormóður Torfason</persName>
	    <persName xml:lang="la">Thormodus Torfæus</persName>
	    <birth notBefore="1636-05-27" notAfter="1636-05-27">27 May 1636 <placeName
              ><region type="geog">Engey</region><country
                  key="IS"
                >Iceland</country></placeName></birth>
	    <death
              notBefore="1719-01-31"
              notAfter="1719-01-31"
            >31 January 1719 <placeName><settlement
                  type="farm"
                >Stangeland</settlement><region
                  type="geog"
                >Karmøya</region><country
                  key="NO"
                >Norway</country></placeName></death>
	    <residence>
	      <date from="1636" to="1654">1636-1654</date>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1654" to="1657">1654-1657</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1657" to="1658">1657-58</date>
	      <placeName>
		<country key="IS">Iceland</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1658" to="1659">1658-59</date>
	      <placeName>
		<settlement type="city">Stavanger</settlement>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1659" to="1664">1659-64</date>
	      <placeName>
		<settlement type="city">Copenhagen</settlement>
		<country key="DK">Denmark</country>
	      </placeName>
	    </residence>
	    <residence>
	      <date from="1664" to="1719">1664-1719</date>
	      <placeName>
		<settlement type="farm">Stangeland</settlement>
		<region type="geog">Karmøya</region>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <bibl><ref
                target="DBL"
              >Dansk biografisk Leksikon</ref> XXIV, pp. 196-99</bibl>
	  </person>
	  <person xml:id="ThrGer01" sex="1" role="owner">
	    <persName>Þróndr Gerðarsson (or Garðarsson)</persName>
	    <death notBefore="1381" notAfter="1381">1381</death>
	    <residence>
	      <placeName>
		<settlement type="city">Nidaros (Trondheim)</settlement>
		<country key="NO">Norway</country>
	      </placeName>
	    </residence>
	    <occupation>Archbishop</occupation>
	  </person>
	  <person xml:id="TueGad01" sex="1" role="scholar" rend="nolist">
	    <persName xml:lang="da">Tue Riise Gad</persName>
	    <birth notBefore="1918" notAfter="1918">17 October 1918 <placeName
              ><settlement type="city">Værløse</settlement></placeName></birth>
	    <death notBefore="2001" notAfter="2001">2001</death>
	    <occupation>Librarian, author</occupation>
	  </person>
	  <person xml:id="Urb01" sex="1" role="addresee">
	    <persName xml:lang="la">Urban V</persName>
	    <persName xml:lang="fr">Guillaume de Grimoard</persName>
	    <birth notBefore="1310" notAfter="1310">1310 
	    <placeName><settlement type="castle">Grisac</settlement><region
                  type="county"
                >Languedoc</region><country
                  key="FR"
                >France</country></placeName></birth>
	    <death notBefore="1370" notAfter="1370">19 December 1370 <placeName
              ><settlement type="city">Avignon</settlement><country
                  key="FR"
                >France</country></placeName></death>
	    <occupation>Pope (1362-1370)</occupation>
	  </person>
	  <person xml:id="VerDah01" sex="1" role="scholar">
	    <persName xml:lang="da">Verner Dahlerup</persName>
	    <birth notBefore="1859" notAfter="1859">1859</birth>
	    <death notBefore="1938" notAfter="1938">1938</death>
	    <occupation>Linguist, lexicographer, philologist</occupation>
	  </person>
	  <person xml:id="VigJon06" sex="1" role="undetermined">
	    <persName xml:lang="is">Vigfús Jónsson</persName>
	    <death notBefore="1585" notAfter="1605">c. 1595</death>
	    <occupation>
	      <foreign xml:lang="is">Sýslumaður</foreign>
	    </occupation>
	  </person>
	</listPerson>
	<listPerson n="Greek">
        <person xml:id="V2-29949">
          <sex value="1" />
          <persName type="full" key="Qemistoklh3s">Θεμιστοκλῆς</persName>
          <birth notAfter="-0501" notBefore="-0550">
            <placeName key="Phrearrhioi">Phrearrhioi</placeName>
          </birth>
          <floruit>s.vi BC</floruit>
          <note type="editorial">dub.</note>
          <bibl>[Themist.], <title>Ep.</title> viii p. 749 =cf. <title
              >APF</title> 6669, II</bibl>
        </person>
        <person xml:id="V2-29950">
          <sex value="1" />
          <persName type="full" key="Qemistoklh3s">Θεμιστοκλῆς</persName>
          <birth notAfter="-0459" notBefore="-0524">
            <placeName key="Phrearrhioi">Phrearrhioi</placeName>
          </birth>
          <floruit>c.524-459BC</floruit>
            <persName type="namevariant" xml:lang="el-grc">Θεμιστο<seg
                type="orth"
              >κλε3ς</seg></persName>
          <state ref="#relationship">
            <label>s. <persName xml:lang="el-grc">Νεοκλῆς I</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. (nat.) <persName
                  xml:lang="el-grc"
                >Διοκλῆς (Alopeke)</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Νεοκλῆς II</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">᾿Αρχέπτολις</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Πολύευκτος</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Κλεόφαντος</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName
                  xml:lang="el-grc"
                >Μνησιπτολέμα</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Νικομάχη</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">᾿Ιταλία</persName></label>
          </state>
          <state ref="#relationship">
            <label>f. <persName xml:lang="el-grc">Σύβαρις</persName></label>
          </state>
          <socecStatus key="archon_epon." notBefore="-0493" notAfter="-0492">
archon epon. — <date>493/2{BC</date></socecStatus>
          <bibl><title>Ag.</title> XXV 664-1049</bibl>
          <bibl><title>AM</title> 106 (1991) p. 151</bibl>
          <bibl><title>IG</title> II<hi rend="sup">2</hi> 1035</bibl>
          <bibl>= <title>SEG</title> XXVI 121, 33, 45</bibl>
          <bibl>&amp; <title>PA/APF</title> 6669</bibl>
          <bibl><title>RE</title> (1)</bibl>
        </person>
        <person xml:id="V2-29951" n="III">
          <sex value="1" />
          <persName type="full" key="Qemistoklh3s">Θεμιστοκλῆς</persName>
          <birth notAfter="-0401" notBefore="-0450">
            <placeName key="Phrearrhioi">Phrearrhioi</placeName>
          </birth>
          <floruit>s.v BC</floruit>
          <state ref="#relationship">
            <label>s. <persName xml:lang="el-grc">Πολίαρχος</persName></label>
          </state>
          <bibl>Paus. i 37 1 = <title>PA/APF</title> 6668</bibl>
        </person>
	</listPerson>
	<listPerson n="Cemetarians">
	  <person sex="1">
	    <age>68</age>
	    <persName>
	      <forename>Alexander</forename>
	      <surname>Miller</surname>
	    </persName>
	    <birth when="1901-11-12" />
	    <death when="1970-01-15" />
	    <nationality key="EN" />
	  </person>
	  <person sex="2">
	    <age>64</age>
	    <persName>
	      <forename>Katerina</forename>
	      <surname>Miller</surname>
	    </persName>
	    <birth when="1919-11-09" />
	    <death when="1984-08-26" />
	    <nationality key="EN" />
	  </person>
	  <person sex="2">
	    <age>29</age>
	    <persName>
	      <forename>Sophia</forename>
	      <surname>Howard</surname>
	    </persName>
	    <birth when="1823">
	      <placeName>
		<settlement>baltimore </settlement>
		<country>USA</country>
	      </placeName>
	    </birth>
	    <death when="1852-05-23">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="US" />
	  </person>
	  <person sex="1">
	    <age>0</age>
	    <persName>
	      <forename>Jessie Howard</forename>
	      <surname>Tyson</surname>
	    </persName>
	    <birth when="1862-11-27">
	      <placeName>
		<settlement>nice </settlement>
		<country>France</country>
	      </placeName>
	    </birth>
	    <death when="1863-02-24">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Itlay</country>
	      </placeName>
	    </death>
	    <nationality key="EN" />
	  </person>
	  <person sex="2">
	    <age>91</age>
	    <persName>
	      <forename>Margaret Graves</forename>
	      <surname>Mather</surname>
	    </persName>
	    <birth when="1878-10-11" />
	    <death when="1969-12-19" />
	    <nationality key="ZZ" />
	  </person>
	  <person sex="2">
	    <age>32</age>
	    <persName>
	      <forename>Esther Edith Hovison</forename>
	      <surname>Cravfvrd</surname>
	    </persName>
	    <birth when="1831-08-16">
	      <placeName>
		<country>Scotland</country>
	      </placeName>
	    </birth>
	    <death when="1864-02-25">
	      <placeName>
		<settlement>Rome</settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="GB" />
	  </person>
	  <person sex="1">
	    <age>65</age>
	    <persName>
	      <forename>Rudolf Friedrich</forename>
	      <surname>Ohle</surname>
	    </persName>
	    <birth when="1864" />
	    <death when="1929" />
	  <nationality key="ZZ" />        </person>
	  <person sex="2">
	    <age>18</age>
	    <persName>
	      <forename>Alma</forename>
	      <surname>Ohle</surname>
	    </persName>
	    <birth when="1916" />
	    <death when="1934" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>Rodolfo</forename>
	      <surname>Taube</surname>
	    </persName>
	    <birth />
	    <death when="1855" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>Eugraf</forename>
	      <surname>Taube-Maydel</surname>
	    </persName>
	    <birth />
	    <death when="1944" />
	  <nationality key="ZZ" />        </person>
	  <person sex="2">
	    <persName>
	      <forename>Mariya</forename>
	      <surname>Taube-Maydel</surname>
	    </persName>
	    <birth />
	    <death when="1951" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>Otto</forename>
	      <surname>Taube</surname>
	    </persName>
	    <birth />
	    <death when="1911" />
	  <nationality key="ZZ" />        </person>
	  <person sex="1">
	    <persName>
	      <forename>L.A.</forename>
	      <surname>Lindholm</surname>
	    </persName>
	    <birth when="1819">
	      <placeName>
		<settlement>stockholm </settlement>
		<country>Sweden</country>
	      </placeName>
	    </birth>
	    <death when="1854">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="SW" />
	    <occupation>painter "genremalare"</occupation>
	  </person>
	  <person sex="1">
	    <age>68</age>
	    <persName>
	      <forename>George</forename>
	      <surname>Todd</surname>
	    </persName>
	    <birth when="1844-08-05">
	      <placeName>
		<settlement>greenock </settlement>
		<country>England</country>
	      </placeName>
	    </birth>
	    <death when="1912-12-25" />
	    <nationality key="GB" />
	  </person>
	  <person sex="2">
	    <persName>
	      <forename>Fanny</forename>
	      <surname>Hunerwadel</surname>
	    </persName>
	    <birth />
	    <death when="1854" />
	    <nationality key="DE" />
	  </person>
	  <person sex="2">
	    <age>1</age>
	    <persName>
	      <forename>Maria Francisca Eleonora</forename>
	      <surname>Bunsen</surname>
	    </persName>
	    <birth when="1820-07-22">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </birth>
	    <death when="1821-07-22">
	      <placeName>
		<settlement>Albano </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="DE" />
	  </person>
	  <person sex="1">
	    <age>1</age>
	    <persName>
	      <forename>Fridericus Gulielmus Iohannis</forename>
	      <surname>Bunsen</surname>
	    </persName>
	    <birth when="1823-04-29">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </birth>
	    <death when="1823-06-20">
	      <placeName>
		<settlement>Rome </settlement>
		<country>Italy</country>
	      </placeName>
	    </death>
	    <nationality key="DE" />
	  </person>
	</listPerson>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <p />
    </body>
  </text>
</TEI>

`````
