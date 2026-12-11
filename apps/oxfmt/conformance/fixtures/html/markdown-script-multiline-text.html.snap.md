# Input

`````html
<div>
  <script type="text/markdown">
    # Title

    <!-- prettier-ignore -->
    | a  |  b |
    |--|--|
    |  c | d |

    <!-- prettier-ignore -->
    - x

    - y

    <!-- prettier-ignore-start -->
    | e | f |
    |--|--|
    <!-- prettier-ignore-end -->
  </script>
</div>

`````

# Output

## `{"printWidth":80}`

`````html
<div>
  <script type="text/markdown">
    # Title

    <!-- prettier-ignore -->
    | a  |  b |
    |--|--|
    |  c | d |

    <!-- prettier-ignore -->
    - x

    - y

    <!-- prettier-ignore-start -->
    | e | f |
    |--|--|
    <!-- prettier-ignore-end -->
  </script>
</div>

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore","singleAttributePerLine":true}`

`````html
<div>
  <script type="text/markdown">
    # Title

    <!-- prettier-ignore -->
    | a  |  b |
    |--|--|
    |  c | d |

    <!-- prettier-ignore -->
    - x

    - y

    <!-- prettier-ignore-start -->
    | e | f |
    |--|--|
    <!-- prettier-ignore-end -->
  </script>
</div>

`````

## `{"printWidth":120,"htmlWhitespaceSensitivity":"strict","bracketSameLine":true}`

`````html
<div>
  <script type="text/markdown">
    # Title

    <!-- prettier-ignore -->
    | a  |  b |
    |--|--|
    |  c | d |

    <!-- prettier-ignore -->
    - x

    - y

    <!-- prettier-ignore-start -->
    | e | f |
    |--|--|
    <!-- prettier-ignore-end -->
  </script>
</div>

`````
