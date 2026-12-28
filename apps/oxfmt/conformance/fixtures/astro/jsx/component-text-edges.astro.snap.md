# Input

`````astro
<Button>
  Code
</Button>
<Comp> a <b>x</b></Comp>
<Comp>
  {" "}
  Preview{" "}
</Comp>
<Comp> a </Comp>
<AnchorHeading level="2" id="a">A heading</AnchorHeading>
<Comp>a<i>x</i>b</Comp>
<Comp> a</Comp>
<Comp>a </Comp>
<Button> Save changes </Button>
<Comp> a text long enough that the children of this component no longer fit on one line </Comp>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<Button>
  Code
</Button>
<Comp> a <b>x</b></Comp>
<Comp>
  {" "}
  Preview{" "}
</Comp>
<Comp> a </Comp>
<AnchorHeading level="2" id="a">A heading</AnchorHeading>
<Comp>a<i>x</i>b</Comp>
<Comp> a</Comp>
<Comp>a </Comp>
<Button> Save changes </Button>
<Comp>
  a text long enough that the children of this component no longer fit on one
  line
</Comp>

`````
