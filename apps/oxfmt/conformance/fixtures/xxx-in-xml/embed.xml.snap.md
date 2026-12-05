# Input

`````xml
<root>
  <style type="text/css">a{color:red}</style>
  <script type="text/javascript">const   x=1</script>
  <json>{"a":1,"b":2}</json>
</root>

`````

# Output

## `{"printWidth":80}`

`````xml
<root>
  <style type="text/css">
a {
  color: red;
}
  </style>
  <script type="text/javascript">
const x = 1;
  </script>
  <json>
{ "a": 1, "b": 2 }
  </json>
</root>

`````

## `{"printWidth":80,"embeddedLanguageFormatting":"off"}`

`````xml
<root>
  <style type="text/css">a{color:red}</style>
  <script type="text/javascript">const   x=1</script>
  <json>{"a":1,"b":2}</json>
</root>

`````
