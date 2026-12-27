<script>
/* oxlint-disable no-debugger */
export const a = 1;
</script>

<script setup>
debugger;
/* oxlint-enable no-debugger */
// oxlint-disable-next-line no-debugger
const b = a;
</script>
