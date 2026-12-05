# externals/libxml2/schemas/vdv-first4_2.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -21,9 +21,10 @@
 		</character>
 		<character id="Schroeder">
 			<name>Schroeder</name>
 			<born>2000-01-20Z</born>
-			<qualification>brought classical music to the Peanuts strip</qualification>
+			<qualification
+      >brought classical music to the Peanuts strip</qualification>
 		</character>
 		<character id="Lucy">
 			<name>Lucy</name>
 			<born>1952-03-03</born>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- $Header: /cvs/gnome/gnome-xml/test/schemas/vdv-first3_0.xml,v 1.1 2003/11/22 20:37:51 veillard Exp $ -->
<library>
	<book id="b0836217462" available="true">
		<isbn>0836217462</isbn>
		<title lang="en">Being a Dog Is a Full-Time Job</title>
		<author id="CMS">
			<name>Charles M Schulz</name>
			<born>1922-11-26</born>
			<dead>2000-02-12</dead>
		</author>
		<character id="PP">
			<name>Peppermint Patty</name>
			<born>1966-08-22</born>
			<qualification>bold, brash and tomboyish</qualification>
		</character>
		<character id="Snoopy">
			<name>Snoopy</name>
			<born>1950-10-04</born>
			<qualification>extroverted beagle</qualification>
		</character>
		<character id="Schroeder">
			<name>Schroeder</name>
			<born>2000-01-20Z</born>
			<qualification
      >brought classical music to the Peanuts strip</qualification>
		</character>
		<character id="Lucy">
			<name>Lucy</name>
			<born>1952-03-03</born>
			<qualification>bossy, crabby and selfish</qualification>
		</character>
	</book>
</library>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- $Header: /cvs/gnome/gnome-xml/test/schemas/vdv-first3_0.xml,v 1.1 2003/11/22 20:37:51 veillard Exp $ -->
<library>
	<book id="b0836217462" available="true">
		<isbn>0836217462</isbn>
		<title lang="en">Being a Dog Is a Full-Time Job</title>
		<author id="CMS">
			<name>Charles M Schulz</name>
			<born>1922-11-26</born>
			<dead>2000-02-12</dead>
		</author>
		<character id="PP">
			<name>Peppermint Patty</name>
			<born>1966-08-22</born>
			<qualification>bold, brash and tomboyish</qualification>
		</character>
		<character id="Snoopy">
			<name>Snoopy</name>
			<born>1950-10-04</born>
			<qualification>extroverted beagle</qualification>
		</character>
		<character id="Schroeder">
			<name>Schroeder</name>
			<born>2000-01-20Z</born>
			<qualification>brought classical music to the Peanuts strip</qualification>
		</character>
		<character id="Lucy">
			<name>Lucy</name>
			<born>1952-03-03</born>
			<qualification>bossy, crabby and selfish</qualification>
		</character>
	</book>
</library>

`````
