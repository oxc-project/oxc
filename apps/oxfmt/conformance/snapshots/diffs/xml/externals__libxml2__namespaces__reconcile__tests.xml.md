# externals/libxml2/namespaces/reconcile/tests.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -35,9 +35,11 @@
     ><![CDATA[<p2 xmlns="urn:test:ZZZ"><a xmlns="urn:test:AAA"/><b xmlns="urn:test:BBB"/></p2>]]></expected>
 	</test>
 
 	<test name="adopt_recon">		
-		<doc name="doc1"><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
+		<doc
+      name="doc1"
+    ><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
 		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
 		<var name="a">
 			<xpath doc="doc1" select-node="/a:p1/a:a">
 				<reg-ns prefix="a" ns="urn:test:AAA" />
@@ -56,9 +58,11 @@
     ><![CDATA[<a:p2 xmlns:a="urn:test:AAA"><a:a/></a:p2>]]></expected>
 	</test>
 
 	<test name="adopt_recon_attr">		
-		<doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
+		<doc
+      name="doc1"
+    ><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
 		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
 		<var name="attr">
 			<xpath doc="doc1" select-node="/p1/@b:attr">
 				<reg-ns prefix="b" ns="urn:test:BBB" />
@@ -78,9 +82,11 @@
 	</test>
 
 	<test name="adopt_recon_attr_2">		
 	    <!-- Here we will specify a destination-parent for adoption. -->
-		<doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
+		<doc
+      name="doc1"
+    ><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
 		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
 		<var name="attr">
 			<xpath doc="doc1" select-node="/p1/@b:attr">
 				<reg-ns prefix="b" ns="urn:test:BBB" />
@@ -100,9 +106,11 @@
 	</test>
 
 	<test name="adopt_recon_attr_3">		
 	    <!-- Conflicting ns-prefixes for the added attribute. -->
-		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
+		<doc
+      name="doc1"
+    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
 		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:aaa"/>]]></doc>
 		<var name="attr">
 			<xpath doc="doc1" select-node="/p1/@a:attr">
 				<reg-ns prefix="a" ns="urn:test:AAA" />
@@ -122,9 +130,11 @@
 	</test>
 
 	<test name="adopt_recon_attr_4">
 	    <!-- Qualified attribute added to default namespaced elem. -->
-		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
+		<doc
+      name="doc1"
+    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
 		<doc name="doc2"><![CDATA[<p2 xmlns="urn:test:AAA"/>]]></doc>
 		<var name="attr">
 			<xpath doc="doc1" select-node="/p1/@a:attr">
 				<reg-ns prefix="a" ns="urn:test:AAA" />
@@ -144,10 +154,12 @@
 	</test>
 
 	<test name="adopt_recon_attr_5">
 		<!-- Shadowed and conflicting prefix. dest-parent IS given. -->
-		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
 		<doc
+      name="doc1"
+    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
+		<doc
       name="doc2"
     ><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
 		<var name="attr">
 			<xpath doc="doc1" select-node="/p1/@a:attr">
@@ -162,20 +174,20 @@
 		<adopt dest-doc="doc2" node="attr" dest-parent="p3" />
 		<append-child parent="p3" child="attr" />
 		<!-- Note that we don't need to reconcile here, since done during
 		     adoption. -->
-		<expected
-      doc="doc2"
-    ><![CDATA[
+		<expected doc="doc2"><![CDATA[
 <p2 xmlns:a="urn:test:AAA">
 	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
 </p2>]]></expected>
 	</test>
 
 	<test name="adopt_recon_attr_6">
 		<!-- Shadowed and conflicting prefix. dest-parent NOT given. -->
-		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
 		<doc
+      name="doc1"
+    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
+		<doc
       name="doc2"
     ><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
 		<var name="attr">
 			<xpath doc="doc1" select-node="/p1/@a:attr">
@@ -189,21 +201,17 @@
 		</var>		
 		<adopt dest-doc="doc2" node="attr" />
 		<append-child parent="p3" child="attr" />
 		<reconcile-ns node="p3" />
-		<expected
-      doc="doc2"
-    ><![CDATA[
+		<expected doc="doc2"><![CDATA[
 <p2 xmlns:a="urn:test:AAA">
 	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
 </p2>]]></expected>
 	</test>
 	
 	<test name="shadow_1">
 		
-		<doc
-      name="doc"
-    ><![CDATA[
+		<doc name="doc"><![CDATA[
 <foo xmlns:foo="urn:test:mine">
 	<p xmlns:bar="urn:test:mine"/>
 	<a1>
 		<a2 xmlns:bar="urn:test:OTHER">
@@ -220,11 +228,9 @@
 		</var>
 		<remove node="a1" />
 		<append-child parent="p" child="a1" />
 		<reconcile-ns node="a1" />		
-		<expected
-      doc="doc"
-    ><![CDATA[
+		<expected doc="doc"><![CDATA[
 <foo xmlns:foo="urn:test:mine">
 	<p xmlns:bar="urn:test:mine">
 		<a1>
 			<a2 xmlns:bar="urn:test:OTHER">
@@ -237,11 +243,9 @@
 	</test>
 
 	<test name="norm_1">
 		
-		<doc
-      name="doc"
-    ><![CDATA[
+		<doc name="doc"><![CDATA[
 <foo>
 	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
 		<a:a>
 			<b:b a:attr="dont" c:attr="panic"/>
@@ -260,11 +264,9 @@
 		</var>
 		<remove node="a" />
 		<append-child parent="p2" child="a" />
 		<reconcile-ns node="a" />		
-		<expected
-      doc="doc"
-    ><![CDATA[
+		<expected doc="doc"><![CDATA[
 <foo>
 	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
 	<p2>
 		<a:a xmlns:a="urn:test:A">

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" ?>
<tests>
	<test name="adopt_recon_default">
		
		<doc name="doc1"><![CDATA[<p1 xmlns="urn:test:AAA"><a/></p1>]]></doc>
		<doc name="doc2"><![CDATA[<p1 xmlns="urn:test:BBB"><b/></p1>]]></doc>
		<doc name="doc3"><![CDATA[<p2 xmlns="urn:test:ZZZ"/>]]></doc>
		<var name="a">
			<xpath doc="doc1" select-node="/a:p1/a:a">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="b">
			<xpath doc="doc2" select-node="/b:p1/b:b">
				<reg-ns prefix="b" ns="urn:test:BBB" />				
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc3" select-node="/z:p2">
				<reg-ns prefix="z" ns="urn:test:ZZZ" />				
			</xpath>
		</var>

		<remove node="a" />
		<adopt dest-doc="doc3" node="a" />
		<append-child parent="p2" child="a" />

		<!-- This time without a previous removing. -->
		<adopt dest-doc="doc3" node="b" />
		<append-child parent="p2" child="b" />

		<reconcile-ns node="p2" />
		<expected
      doc="doc3"
    ><![CDATA[<p2 xmlns="urn:test:ZZZ"><a xmlns="urn:test:AAA"/><b xmlns="urn:test:BBB"/></p2>]]></expected>
	</test>

	<test name="adopt_recon">		
		<doc
      name="doc1"
    ><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
		<var name="a">
			<xpath doc="doc1" select-node="/a:p1/a:a">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />				
			</xpath>
		</var>
		<adopt dest-doc="doc2" node="a" />
		<append-child parent="p2" child="a" />
		<reconcile-ns node="a" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:AAA"><a:a/></a:p2>]]></expected>
	</test>

	<test name="adopt_recon_attr">		
		<doc
      name="doc1"
    ><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@b:attr">
				<reg-ns prefix="b" ns="urn:test:BBB" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />				
			</xpath>
		</var>
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_2">		
	    <!-- Here we will specify a destination-parent for adoption. -->
		<doc
      name="doc1"
    ><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@b:attr">
				<reg-ns prefix="b" ns="urn:test:BBB" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />				
			</xpath>
		</var>		
		<adopt dest-doc="doc2" dest-parent="p2" node="attr" />		
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_3">		
	    <!-- Conflicting ns-prefixes for the added attribute. -->
		<doc
      name="doc1"
    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:aaa"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:aaa" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:aaa" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_4">
	    <!-- Qualified attribute added to default namespaced elem. -->
		<doc
      name="doc1"
    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<p2 xmlns="urn:test:AAA"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<p2 xmlns="urn:test:AAA" xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_5">
		<!-- Shadowed and conflicting prefix. dest-parent IS given. -->
		<doc
      name="doc1"
    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc
      name="doc2"
    ><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p3">
			<xpath doc="doc2" select-node="/p2/a:p3">
				<reg-ns prefix="a" ns="urn:test:ZZZ" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" dest-parent="p3" />
		<append-child parent="p3" child="attr" />
		<!-- Note that we don't need to reconcile here, since done during
		     adoption. -->
		<expected doc="doc2"><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
	</test>

	<test name="adopt_recon_attr_6">
		<!-- Shadowed and conflicting prefix. dest-parent NOT given. -->
		<doc
      name="doc1"
    ><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc
      name="doc2"
    ><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p3">
			<xpath doc="doc2" select-node="/p2/a:p3">
				<reg-ns prefix="a" ns="urn:test:ZZZ" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p3" child="attr" />
		<reconcile-ns node="p3" />
		<expected doc="doc2"><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
	</test>
	
	<test name="shadow_1">
		
		<doc name="doc"><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine"/>
	<a1>
		<a2 xmlns:bar="urn:test:OTHER">
			<foo:a3/>
		</a2>
	</a1>
</foo>
]]></doc>
		<var name="a1">
			<xpath doc="doc" select-node="/foo/a1" />
		</var>
		<var name="p">
			<xpath doc="doc" select-node="/foo/p" />
		</var>
		<remove node="a1" />
		<append-child parent="p" child="a1" />
		<reconcile-ns node="a1" />		
		<expected doc="doc"><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine">
		<a1>
			<a2 xmlns:bar="urn:test:OTHER">
				<foo:a3/>
			</a2>
		</a1>
	</p>
</foo>
]]></expected>
	</test>

	<test name="norm_1">
		
		<doc name="doc"><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
		<a:a>
			<b:b a:attr="dont" c:attr="panic"/>
		</a:a>
	</p1>
	<p2/>
</foo>
]]></doc>
		<var name="a">
			<xpath doc="doc" select-node="/foo/p1/a:a">
				<reg-ns prefix="a" ns="urn:test:A" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc" select-node="/foo/p2" />
		</var>
		<remove node="a" />
		<append-child parent="p2" child="a" />
		<reconcile-ns node="a" />		
		<expected doc="doc"><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
	<p2>
		<a:a xmlns:a="urn:test:A">
			<b:b xmlns:b="urn:test:B" xmlns:c="urn:test:C" a:attr="dont" c:attr="panic"/>
		</a:a>
	</p2>
</foo>
]]></expected>
	</test>
</tests>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" ?>
<tests>
	<test name="adopt_recon_default">
		
		<doc name="doc1"><![CDATA[<p1 xmlns="urn:test:AAA"><a/></p1>]]></doc>
		<doc name="doc2"><![CDATA[<p1 xmlns="urn:test:BBB"><b/></p1>]]></doc>
		<doc name="doc3"><![CDATA[<p2 xmlns="urn:test:ZZZ"/>]]></doc>
		<var name="a">
			<xpath doc="doc1" select-node="/a:p1/a:a">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="b">
			<xpath doc="doc2" select-node="/b:p1/b:b">
				<reg-ns prefix="b" ns="urn:test:BBB" />				
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc3" select-node="/z:p2">
				<reg-ns prefix="z" ns="urn:test:ZZZ" />				
			</xpath>
		</var>

		<remove node="a" />
		<adopt dest-doc="doc3" node="a" />
		<append-child parent="p2" child="a" />

		<!-- This time without a previous removing. -->
		<adopt dest-doc="doc3" node="b" />
		<append-child parent="p2" child="b" />

		<reconcile-ns node="p2" />
		<expected
      doc="doc3"
    ><![CDATA[<p2 xmlns="urn:test:ZZZ"><a xmlns="urn:test:AAA"/><b xmlns="urn:test:BBB"/></p2>]]></expected>
	</test>

	<test name="adopt_recon">		
		<doc name="doc1"><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
		<var name="a">
			<xpath doc="doc1" select-node="/a:p1/a:a">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />				
			</xpath>
		</var>
		<adopt dest-doc="doc2" node="a" />
		<append-child parent="p2" child="a" />
		<reconcile-ns node="a" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:AAA"><a:a/></a:p2>]]></expected>
	</test>

	<test name="adopt_recon_attr">		
		<doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@b:attr">
				<reg-ns prefix="b" ns="urn:test:BBB" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />				
			</xpath>
		</var>
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_2">		
	    <!-- Here we will specify a destination-parent for adoption. -->
		<doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@b:attr">
				<reg-ns prefix="b" ns="urn:test:BBB" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />				
			</xpath>
		</var>		
		<adopt dest-doc="doc2" dest-parent="p2" node="attr" />		
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_3">		
	    <!-- Conflicting ns-prefixes for the added attribute. -->
		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:aaa"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:aaa" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<a:p2 xmlns:a="urn:test:aaa" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_4">
	    <!-- Qualified attribute added to default namespaced elem. -->
		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc name="doc2"><![CDATA[<p2 xmlns="urn:test:AAA"/>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc2" select-node="/a:p2">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p2" child="attr" />
		<reconcile-ns node="p2" />
		<expected
      doc="doc2"
    ><![CDATA[<p2 xmlns="urn:test:AAA" xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></expected>
	</test>

	<test name="adopt_recon_attr_5">
		<!-- Shadowed and conflicting prefix. dest-parent IS given. -->
		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc
      name="doc2"
    ><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p3">
			<xpath doc="doc2" select-node="/p2/a:p3">
				<reg-ns prefix="a" ns="urn:test:ZZZ" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" dest-parent="p3" />
		<append-child parent="p3" child="attr" />
		<!-- Note that we don't need to reconcile here, since done during
		     adoption. -->
		<expected
      doc="doc2"
    ><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
	</test>

	<test name="adopt_recon_attr_6">
		<!-- Shadowed and conflicting prefix. dest-parent NOT given. -->
		<doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
		<doc
      name="doc2"
    ><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
		<var name="attr">
			<xpath doc="doc1" select-node="/p1/@a:attr">
				<reg-ns prefix="a" ns="urn:test:AAA" />
			</xpath>
		</var>
		<var name="p3">
			<xpath doc="doc2" select-node="/p2/a:p3">
				<reg-ns prefix="a" ns="urn:test:ZZZ" />
			</xpath>
		</var>		
		<adopt dest-doc="doc2" node="attr" />
		<append-child parent="p3" child="attr" />
		<reconcile-ns node="p3" />
		<expected
      doc="doc2"
    ><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
	</test>
	
	<test name="shadow_1">
		
		<doc
      name="doc"
    ><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine"/>
	<a1>
		<a2 xmlns:bar="urn:test:OTHER">
			<foo:a3/>
		</a2>
	</a1>
</foo>
]]></doc>
		<var name="a1">
			<xpath doc="doc" select-node="/foo/a1" />
		</var>
		<var name="p">
			<xpath doc="doc" select-node="/foo/p" />
		</var>
		<remove node="a1" />
		<append-child parent="p" child="a1" />
		<reconcile-ns node="a1" />		
		<expected
      doc="doc"
    ><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine">
		<a1>
			<a2 xmlns:bar="urn:test:OTHER">
				<foo:a3/>
			</a2>
		</a1>
	</p>
</foo>
]]></expected>
	</test>

	<test name="norm_1">
		
		<doc
      name="doc"
    ><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
		<a:a>
			<b:b a:attr="dont" c:attr="panic"/>
		</a:a>
	</p1>
	<p2/>
</foo>
]]></doc>
		<var name="a">
			<xpath doc="doc" select-node="/foo/p1/a:a">
				<reg-ns prefix="a" ns="urn:test:A" />
			</xpath>
		</var>
		<var name="p2">
			<xpath doc="doc" select-node="/foo/p2" />
		</var>
		<remove node="a" />
		<append-child parent="p2" child="a" />
		<reconcile-ns node="a" />		
		<expected
      doc="doc"
    ><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
	<p2>
		<a:a xmlns:a="urn:test:A">
			<b:b xmlns:b="urn:test:B" xmlns:c="urn:test:C" a:attr="dont" c:attr="panic"/>
		</a:a>
	</p2>
</foo>
]]></expected>
	</test>
</tests>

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
@@ -247,10 +247,9 @@
       child="attr"
       parent="p3"/>
     <!-- Note that we don't need to reconcile here, since done during
 		     adoption. -->
-    <expected
-      doc="doc2"><![CDATA[
+    <expected doc="doc2"><![CDATA[
 <p2 xmlns:a="urn:test:AAA">
 	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
 </p2>]]></expected>
   </test>
@@ -284,18 +283,16 @@
     <append-child
       child="attr"
       parent="p3"/>
     <reconcile-ns node="p3"/>
-    <expected
-      doc="doc2"><![CDATA[
+    <expected doc="doc2"><![CDATA[
 <p2 xmlns:a="urn:test:AAA">
 	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
 </p2>]]></expected>
   </test>
 
   <test name="shadow_1">
-    <doc
-      name="doc"><![CDATA[
+    <doc name="doc"><![CDATA[
 <foo xmlns:foo="urn:test:mine">
 	<p xmlns:bar="urn:test:mine"/>
 	<a1>
 		<a2 xmlns:bar="urn:test:OTHER">
@@ -318,10 +315,9 @@
     <append-child
       child="a1"
       parent="p"/>
     <reconcile-ns node="a1"/>
-    <expected
-      doc="doc"><![CDATA[
+    <expected doc="doc"><![CDATA[
 <foo xmlns:foo="urn:test:mine">
 	<p xmlns:bar="urn:test:mine">
 		<a1>
 			<a2 xmlns:bar="urn:test:OTHER">
@@ -333,10 +329,9 @@
 ]]></expected>
   </test>
 
   <test name="norm_1">
-    <doc
-      name="doc"><![CDATA[
+    <doc name="doc"><![CDATA[
 <foo>
 	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
 		<a:a>
 			<b:b a:attr="dont" c:attr="panic"/>
@@ -363,10 +358,9 @@
     <append-child
       child="a"
       parent="p2"/>
     <reconcile-ns node="a"/>
-    <expected
-      doc="doc"><![CDATA[
+    <expected doc="doc"><![CDATA[
 <foo>
 	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
 	<p2>
 		<a:a xmlns:a="urn:test:A">

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0"?>
<tests>
  <test name="adopt_recon_default">
    <doc name="doc1"><![CDATA[<p1 xmlns="urn:test:AAA"><a/></p1>]]></doc>
    <doc name="doc2"><![CDATA[<p1 xmlns="urn:test:BBB"><b/></p1>]]></doc>
    <doc name="doc3"><![CDATA[<p2 xmlns="urn:test:ZZZ"/>]]></doc>
    <var name="a">
      <xpath
        doc="doc1"
        select-node="/a:p1/a:a">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="b">
      <xpath
        doc="doc2"
        select-node="/b:p1/b:b">
        <reg-ns
          ns="urn:test:BBB"
          prefix="b"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc3"
        select-node="/z:p2">
        <reg-ns
          ns="urn:test:ZZZ"
          prefix="z"/>
      </xpath>
    </var>

    <remove node="a"/>
    <adopt
      dest-doc="doc3"
      node="a"/>
    <append-child
      child="a"
      parent="p2"/>

    <!-- This time without a previous removing. -->
    <adopt
      dest-doc="doc3"
      node="b"/>
    <append-child
      child="b"
      parent="p2"/>

    <reconcile-ns node="p2"/>
    <expected
      doc="doc3"><![CDATA[<p2 xmlns="urn:test:ZZZ"><a xmlns="urn:test:AAA"/><b xmlns="urn:test:BBB"/></p2>]]></expected>
  </test>

  <test name="adopt_recon">
    <doc name="doc1"><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name="a">
      <xpath
        doc="doc1"
        select-node="/a:p1/a:a">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="a"/>
    <append-child
      child="a"
      parent="p2"/>
    <reconcile-ns node="a"/>
    <expected doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"><a:a/></a:p2>]]></expected>
  </test>

  <test name="adopt_recon_attr">
    <doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@b:attr">
        <reg-ns
          ns="urn:test:BBB"
          prefix="b"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_2">
    <!-- Here we will specify a destination-parent for adoption. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@b:attr">
        <reg-ns
          ns="urn:test:BBB"
          prefix="b"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      dest-parent="p2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_3">
    <!-- Conflicting ns-prefixes for the added attribute. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:aaa"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:aaa"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:aaa" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_4">
    <!-- Qualified attribute added to default namespaced elem. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<p2 xmlns="urn:test:AAA"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<p2 xmlns="urn:test:AAA" xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_5">
    <!-- Shadowed and conflicting prefix. dest-parent IS given. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc
      name="doc2"><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p3">
      <xpath
        doc="doc2"
        select-node="/p2/a:p3">
        <reg-ns
          ns="urn:test:ZZZ"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      dest-parent="p3"
      node="attr"/>
    <append-child
      child="attr"
      parent="p3"/>
    <!-- Note that we don't need to reconcile here, since done during
		     adoption. -->
    <expected doc="doc2"><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name="adopt_recon_attr_6">
    <!-- Shadowed and conflicting prefix. dest-parent NOT given. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc
      name="doc2"><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p3">
      <xpath
        doc="doc2"
        select-node="/p2/a:p3">
        <reg-ns
          ns="urn:test:ZZZ"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p3"/>
    <reconcile-ns node="p3"/>
    <expected doc="doc2"><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name="shadow_1">
    <doc name="doc"><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine"/>
	<a1>
		<a2 xmlns:bar="urn:test:OTHER">
			<foo:a3/>
		</a2>
	</a1>
</foo>
]]></doc>
    <var name="a1">
      <xpath
        doc="doc"
        select-node="/foo/a1"/>
    </var>
    <var name="p">
      <xpath
        doc="doc"
        select-node="/foo/p"/>
    </var>
    <remove node="a1"/>
    <append-child
      child="a1"
      parent="p"/>
    <reconcile-ns node="a1"/>
    <expected doc="doc"><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine">
		<a1>
			<a2 xmlns:bar="urn:test:OTHER">
				<foo:a3/>
			</a2>
		</a1>
	</p>
</foo>
]]></expected>
  </test>

  <test name="norm_1">
    <doc name="doc"><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
		<a:a>
			<b:b a:attr="dont" c:attr="panic"/>
		</a:a>
	</p1>
	<p2/>
</foo>
]]></doc>
    <var name="a">
      <xpath
        doc="doc"
        select-node="/foo/p1/a:a">
        <reg-ns
          ns="urn:test:A"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc"
        select-node="/foo/p2"/>
    </var>
    <remove node="a"/>
    <append-child
      child="a"
      parent="p2"/>
    <reconcile-ns node="a"/>
    <expected doc="doc"><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
	<p2>
		<a:a xmlns:a="urn:test:A">
			<b:b xmlns:b="urn:test:B" xmlns:c="urn:test:C" a:attr="dont" c:attr="panic"/>
		</a:a>
	</p2>
</foo>
]]></expected>
  </test>
</tests>

`````

### Expected (prettier)

`````xml
<?xml version="1.0"?>
<tests>
  <test name="adopt_recon_default">
    <doc name="doc1"><![CDATA[<p1 xmlns="urn:test:AAA"><a/></p1>]]></doc>
    <doc name="doc2"><![CDATA[<p1 xmlns="urn:test:BBB"><b/></p1>]]></doc>
    <doc name="doc3"><![CDATA[<p2 xmlns="urn:test:ZZZ"/>]]></doc>
    <var name="a">
      <xpath
        doc="doc1"
        select-node="/a:p1/a:a">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="b">
      <xpath
        doc="doc2"
        select-node="/b:p1/b:b">
        <reg-ns
          ns="urn:test:BBB"
          prefix="b"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc3"
        select-node="/z:p2">
        <reg-ns
          ns="urn:test:ZZZ"
          prefix="z"/>
      </xpath>
    </var>

    <remove node="a"/>
    <adopt
      dest-doc="doc3"
      node="a"/>
    <append-child
      child="a"
      parent="p2"/>

    <!-- This time without a previous removing. -->
    <adopt
      dest-doc="doc3"
      node="b"/>
    <append-child
      child="b"
      parent="p2"/>

    <reconcile-ns node="p2"/>
    <expected
      doc="doc3"><![CDATA[<p2 xmlns="urn:test:ZZZ"><a xmlns="urn:test:AAA"/><b xmlns="urn:test:BBB"/></p2>]]></expected>
  </test>

  <test name="adopt_recon">
    <doc name="doc1"><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name="a">
      <xpath
        doc="doc1"
        select-node="/a:p1/a:a">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="a"/>
    <append-child
      child="a"
      parent="p2"/>
    <reconcile-ns node="a"/>
    <expected doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"><a:a/></a:p2>]]></expected>
  </test>

  <test name="adopt_recon_attr">
    <doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@b:attr">
        <reg-ns
          ns="urn:test:BBB"
          prefix="b"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_2">
    <!-- Here we will specify a destination-parent for adoption. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@b:attr">
        <reg-ns
          ns="urn:test:BBB"
          prefix="b"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      dest-parent="p2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_3">
    <!-- Conflicting ns-prefixes for the added attribute. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:aaa"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:aaa"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<a:p2 xmlns:a="urn:test:aaa" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_4">
    <!-- Qualified attribute added to default namespaced elem. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name="doc2"><![CDATA[<p2 xmlns="urn:test:AAA"/>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc2"
        select-node="/a:p2">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p2"/>
    <reconcile-ns node="p2"/>
    <expected
      doc="doc2"><![CDATA[<p2 xmlns="urn:test:AAA" xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></expected>
  </test>

  <test name="adopt_recon_attr_5">
    <!-- Shadowed and conflicting prefix. dest-parent IS given. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc
      name="doc2"><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p3">
      <xpath
        doc="doc2"
        select-node="/p2/a:p3">
        <reg-ns
          ns="urn:test:ZZZ"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      dest-parent="p3"
      node="attr"/>
    <append-child
      child="attr"
      parent="p3"/>
    <!-- Note that we don't need to reconcile here, since done during
		     adoption. -->
    <expected
      doc="doc2"><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name="adopt_recon_attr_6">
    <!-- Shadowed and conflicting prefix. dest-parent NOT given. -->
    <doc name="doc1"><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc
      name="doc2"><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name="attr">
      <xpath
        doc="doc1"
        select-node="/p1/@a:attr">
        <reg-ns
          ns="urn:test:AAA"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p3">
      <xpath
        doc="doc2"
        select-node="/p2/a:p3">
        <reg-ns
          ns="urn:test:ZZZ"
          prefix="a"/>
      </xpath>
    </var>
    <adopt
      dest-doc="doc2"
      node="attr"/>
    <append-child
      child="attr"
      parent="p3"/>
    <reconcile-ns node="p3"/>
    <expected
      doc="doc2"><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name="shadow_1">
    <doc
      name="doc"><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine"/>
	<a1>
		<a2 xmlns:bar="urn:test:OTHER">
			<foo:a3/>
		</a2>
	</a1>
</foo>
]]></doc>
    <var name="a1">
      <xpath
        doc="doc"
        select-node="/foo/a1"/>
    </var>
    <var name="p">
      <xpath
        doc="doc"
        select-node="/foo/p"/>
    </var>
    <remove node="a1"/>
    <append-child
      child="a1"
      parent="p"/>
    <reconcile-ns node="a1"/>
    <expected
      doc="doc"><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine">
		<a1>
			<a2 xmlns:bar="urn:test:OTHER">
				<foo:a3/>
			</a2>
		</a1>
	</p>
</foo>
]]></expected>
  </test>

  <test name="norm_1">
    <doc
      name="doc"><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
		<a:a>
			<b:b a:attr="dont" c:attr="panic"/>
		</a:a>
	</p1>
	<p2/>
</foo>
]]></doc>
    <var name="a">
      <xpath
        doc="doc"
        select-node="/foo/p1/a:a">
        <reg-ns
          ns="urn:test:A"
          prefix="a"/>
      </xpath>
    </var>
    <var name="p2">
      <xpath
        doc="doc"
        select-node="/foo/p2"/>
    </var>
    <remove node="a"/>
    <append-child
      child="a"
      parent="p2"/>
    <reconcile-ns node="a"/>
    <expected
      doc="doc"><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
	<p2>
		<a:a xmlns:a="urn:test:A">
			<b:b xmlns:b="urn:test:B" xmlns:c="urn:test:C" a:attr="dont" c:attr="panic"/>
		</a:a>
	</p2>
</foo>
]]></expected>
  </test>
</tests>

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
@@ -149,11 +149,9 @@
     <adopt dest-doc='doc2' node='attr' dest-parent='p3' />
     <append-child parent='p3' child='attr' />
     <!-- Note that we don't need to reconcile here, since done during
 		     adoption. -->
-    <expected
-      doc='doc2'
-    ><![CDATA[
+    <expected doc='doc2'><![CDATA[
 <p2 xmlns:a="urn:test:AAA">
 	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
 </p2>]]></expected>
   </test>
@@ -174,20 +172,16 @@
     </var>
     <adopt dest-doc='doc2' node='attr' />
     <append-child parent='p3' child='attr' />
     <reconcile-ns node='p3' />
-    <expected
-      doc='doc2'
-    ><![CDATA[
+    <expected doc='doc2'><![CDATA[
 <p2 xmlns:a="urn:test:AAA">
 	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
 </p2>]]></expected>
   </test>
 
   <test name='shadow_1'>
-    <doc
-      name='doc'
-    ><![CDATA[
+    <doc name='doc'><![CDATA[
 <foo xmlns:foo="urn:test:mine">
 	<p xmlns:bar="urn:test:mine"/>
 	<a1>
 		<a2 xmlns:bar="urn:test:OTHER">
@@ -204,11 +198,9 @@
     </var>
     <remove node='a1' />
     <append-child parent='p' child='a1' />
     <reconcile-ns node='a1' />
-    <expected
-      doc='doc'
-    ><![CDATA[
+    <expected doc='doc'><![CDATA[
 <foo xmlns:foo="urn:test:mine">
 	<p xmlns:bar="urn:test:mine">
 		<a1>
 			<a2 xmlns:bar="urn:test:OTHER">
@@ -220,11 +212,9 @@
 ]]></expected>
   </test>
 
   <test name='norm_1'>
-    <doc
-      name='doc'
-    ><![CDATA[
+    <doc name='doc'><![CDATA[
 <foo>
 	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
 		<a:a>
 			<b:b a:attr="dont" c:attr="panic"/>
@@ -243,11 +233,9 @@
     </var>
     <remove node='a' />
     <append-child parent='p2' child='a' />
     <reconcile-ns node='a' />
-    <expected
-      doc='doc'
-    ><![CDATA[
+    <expected doc='doc'><![CDATA[
 <foo>
 	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
 	<p2>
 		<a:a xmlns:a="urn:test:A">

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' ?>
<tests>
  <test name='adopt_recon_default'>
    <doc name='doc1'><![CDATA[<p1 xmlns="urn:test:AAA"><a/></p1>]]></doc>
    <doc name='doc2'><![CDATA[<p1 xmlns="urn:test:BBB"><b/></p1>]]></doc>
    <doc name='doc3'><![CDATA[<p2 xmlns="urn:test:ZZZ"/>]]></doc>
    <var name='a'>
      <xpath doc='doc1' select-node='/a:p1/a:a'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='b'>
      <xpath doc='doc2' select-node='/b:p1/b:b'>
        <reg-ns prefix='b' ns='urn:test:BBB' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc3' select-node='/z:p2'>
        <reg-ns prefix='z' ns='urn:test:ZZZ' />
      </xpath>
    </var>

    <remove node='a' />
    <adopt dest-doc='doc3' node='a' />
    <append-child parent='p2' child='a' />

    <!-- This time without a previous removing. -->
    <adopt dest-doc='doc3' node='b' />
    <append-child parent='p2' child='b' />

    <reconcile-ns node='p2' />
    <expected
      doc='doc3'
    ><![CDATA[<p2 xmlns="urn:test:ZZZ"><a xmlns="urn:test:AAA"/><b xmlns="urn:test:BBB"/></p2>]]></expected>
  </test>

  <test name='adopt_recon'>
    <doc name='doc1'><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name='a'>
      <xpath doc='doc1' select-node='/a:p1/a:a'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='a' />
    <append-child parent='p2' child='a' />
    <reconcile-ns node='a' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"><a:a/></a:p2>]]></expected>
  </test>

  <test name='adopt_recon_attr'>
    <doc name='doc1'><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@b:attr'>
        <reg-ns prefix='b' ns='urn:test:BBB' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_2'>
    <!-- Here we will specify a destination-parent for adoption. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@b:attr'>
        <reg-ns prefix='b' ns='urn:test:BBB' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' dest-parent='p2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_3'>
    <!-- Conflicting ns-prefixes for the added attribute. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:aaa"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:aaa' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:aaa" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_4'>
    <!-- Qualified attribute added to default namespaced elem. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<p2 xmlns="urn:test:AAA"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<p2 xmlns="urn:test:AAA" xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_5'>
    <!-- Shadowed and conflicting prefix. dest-parent IS given. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p3'>
      <xpath doc='doc2' select-node='/p2/a:p3'>
        <reg-ns prefix='a' ns='urn:test:ZZZ' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' dest-parent='p3' />
    <append-child parent='p3' child='attr' />
    <!-- Note that we don't need to reconcile here, since done during
		     adoption. -->
    <expected doc='doc2'><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name='adopt_recon_attr_6'>
    <!-- Shadowed and conflicting prefix. dest-parent NOT given. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p3'>
      <xpath doc='doc2' select-node='/p2/a:p3'>
        <reg-ns prefix='a' ns='urn:test:ZZZ' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p3' child='attr' />
    <reconcile-ns node='p3' />
    <expected doc='doc2'><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name='shadow_1'>
    <doc name='doc'><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine"/>
	<a1>
		<a2 xmlns:bar="urn:test:OTHER">
			<foo:a3/>
		</a2>
	</a1>
</foo>
]]></doc>
    <var name='a1'>
      <xpath doc='doc' select-node='/foo/a1' />
    </var>
    <var name='p'>
      <xpath doc='doc' select-node='/foo/p' />
    </var>
    <remove node='a1' />
    <append-child parent='p' child='a1' />
    <reconcile-ns node='a1' />
    <expected doc='doc'><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine">
		<a1>
			<a2 xmlns:bar="urn:test:OTHER">
				<foo:a3/>
			</a2>
		</a1>
	</p>
</foo>
]]></expected>
  </test>

  <test name='norm_1'>
    <doc name='doc'><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
		<a:a>
			<b:b a:attr="dont" c:attr="panic"/>
		</a:a>
	</p1>
	<p2/>
</foo>
]]></doc>
    <var name='a'>
      <xpath doc='doc' select-node='/foo/p1/a:a'>
        <reg-ns prefix='a' ns='urn:test:A' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc' select-node='/foo/p2' />
    </var>
    <remove node='a' />
    <append-child parent='p2' child='a' />
    <reconcile-ns node='a' />
    <expected doc='doc'><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
	<p2>
		<a:a xmlns:a="urn:test:A">
			<b:b xmlns:b="urn:test:B" xmlns:c="urn:test:C" a:attr="dont" c:attr="panic"/>
		</a:a>
	</p2>
</foo>
]]></expected>
  </test>
</tests>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' ?>
<tests>
  <test name='adopt_recon_default'>
    <doc name='doc1'><![CDATA[<p1 xmlns="urn:test:AAA"><a/></p1>]]></doc>
    <doc name='doc2'><![CDATA[<p1 xmlns="urn:test:BBB"><b/></p1>]]></doc>
    <doc name='doc3'><![CDATA[<p2 xmlns="urn:test:ZZZ"/>]]></doc>
    <var name='a'>
      <xpath doc='doc1' select-node='/a:p1/a:a'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='b'>
      <xpath doc='doc2' select-node='/b:p1/b:b'>
        <reg-ns prefix='b' ns='urn:test:BBB' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc3' select-node='/z:p2'>
        <reg-ns prefix='z' ns='urn:test:ZZZ' />
      </xpath>
    </var>

    <remove node='a' />
    <adopt dest-doc='doc3' node='a' />
    <append-child parent='p2' child='a' />

    <!-- This time without a previous removing. -->
    <adopt dest-doc='doc3' node='b' />
    <append-child parent='p2' child='b' />

    <reconcile-ns node='p2' />
    <expected
      doc='doc3'
    ><![CDATA[<p2 xmlns="urn:test:ZZZ"><a xmlns="urn:test:AAA"/><b xmlns="urn:test:BBB"/></p2>]]></expected>
  </test>

  <test name='adopt_recon'>
    <doc name='doc1'><![CDATA[<a:p1 xmlns:a="urn:test:AAA"><a:a/></a:p1>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name='a'>
      <xpath doc='doc1' select-node='/a:p1/a:a'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='a' />
    <append-child parent='p2' child='a' />
    <reconcile-ns node='a' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"><a:a/></a:p2>]]></expected>
  </test>

  <test name='adopt_recon_attr'>
    <doc name='doc1'><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@b:attr'>
        <reg-ns prefix='b' ns='urn:test:BBB' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_2'>
    <!-- Here we will specify a destination-parent for adoption. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@b:attr'>
        <reg-ns prefix='b' ns='urn:test:BBB' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' dest-parent='p2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:AAA" xmlns:b="urn:test:BBB" b:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_3'>
    <!-- Conflicting ns-prefixes for the added attribute. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:aaa"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:aaa' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<a:p2 xmlns:a="urn:test:aaa" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_4'>
    <!-- Qualified attribute added to default namespaced elem. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<p2 xmlns="urn:test:AAA"/>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc2' select-node='/a:p2'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p2' child='attr' />
    <reconcile-ns node='p2' />
    <expected doc='doc2'><![CDATA[<p2 xmlns="urn:test:AAA" xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></expected>
  </test>

  <test name='adopt_recon_attr_5'>
    <!-- Shadowed and conflicting prefix. dest-parent IS given. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p3'>
      <xpath doc='doc2' select-node='/p2/a:p3'>
        <reg-ns prefix='a' ns='urn:test:ZZZ' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' dest-parent='p3' />
    <append-child parent='p3' child='attr' />
    <!-- Note that we don't need to reconcile here, since done during
		     adoption. -->
    <expected
      doc='doc2'
    ><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name='adopt_recon_attr_6'>
    <!-- Shadowed and conflicting prefix. dest-parent NOT given. -->
    <doc name='doc1'><![CDATA[<p1 xmlns:a="urn:test:AAA" a:attr="marvin"/>]]></doc>
    <doc name='doc2'><![CDATA[<p2 xmlns:a="urn:test:AAA"><a:p3 xmlns:a="urn:test:ZZZ"/></p2>]]></doc>
    <var name='attr'>
      <xpath doc='doc1' select-node='/p1/@a:attr'>
        <reg-ns prefix='a' ns='urn:test:AAA' />
      </xpath>
    </var>
    <var name='p3'>
      <xpath doc='doc2' select-node='/p2/a:p3'>
        <reg-ns prefix='a' ns='urn:test:ZZZ' />
      </xpath>
    </var>
    <adopt dest-doc='doc2' node='attr' />
    <append-child parent='p3' child='attr' />
    <reconcile-ns node='p3' />
    <expected
      doc='doc2'
    ><![CDATA[
<p2 xmlns:a="urn:test:AAA">
	<a:p3 xmlns:a="urn:test:ZZZ" xmlns:a1="urn:test:AAA" a1:attr="marvin"/>
</p2>]]></expected>
  </test>

  <test name='shadow_1'>
    <doc
      name='doc'
    ><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine"/>
	<a1>
		<a2 xmlns:bar="urn:test:OTHER">
			<foo:a3/>
		</a2>
	</a1>
</foo>
]]></doc>
    <var name='a1'>
      <xpath doc='doc' select-node='/foo/a1' />
    </var>
    <var name='p'>
      <xpath doc='doc' select-node='/foo/p' />
    </var>
    <remove node='a1' />
    <append-child parent='p' child='a1' />
    <reconcile-ns node='a1' />
    <expected
      doc='doc'
    ><![CDATA[
<foo xmlns:foo="urn:test:mine">
	<p xmlns:bar="urn:test:mine">
		<a1>
			<a2 xmlns:bar="urn:test:OTHER">
				<foo:a3/>
			</a2>
		</a1>
	</p>
</foo>
]]></expected>
  </test>

  <test name='norm_1'>
    <doc
      name='doc'
    ><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C">
		<a:a>
			<b:b a:attr="dont" c:attr="panic"/>
		</a:a>
	</p1>
	<p2/>
</foo>
]]></doc>
    <var name='a'>
      <xpath doc='doc' select-node='/foo/p1/a:a'>
        <reg-ns prefix='a' ns='urn:test:A' />
      </xpath>
    </var>
    <var name='p2'>
      <xpath doc='doc' select-node='/foo/p2' />
    </var>
    <remove node='a' />
    <append-child parent='p2' child='a' />
    <reconcile-ns node='a' />
    <expected
      doc='doc'
    ><![CDATA[
<foo>
	<p1 xmlns:a="urn:test:A" xmlns:b="urn:test:B" xmlns:c="urn:test:C"/>		
	<p2>
		<a:a xmlns:a="urn:test:A">
			<b:b xmlns:b="urn:test:B" xmlns:c="urn:test:C" a:attr="dont" c:attr="panic"/>
		</a:a>
	</p2>
</foo>
]]></expected>
  </test>
</tests>

`````
