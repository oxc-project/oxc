# externals/libxml2/schemas/vdv-first1_0.xml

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
 			<born>1951-05-30</born>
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
<!-- $Header: /home/cvsroot/w3c-xml-schema/user/examples/first.xml,v 1.2 2001/11/01 22:03:06 vdv Exp $ -->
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
			<born>1951-05-30</born>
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
<!-- $Header: /home/cvsroot/w3c-xml-schema/user/examples/first.xml,v 1.2 2001/11/01 22:03:06 vdv Exp $ -->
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
			<born>1951-05-30</born>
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
