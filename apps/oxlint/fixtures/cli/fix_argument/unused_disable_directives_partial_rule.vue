<script>
// 日本語のコメント 🎉
/* oxlint-disable no-debugger */
export const a = 1;
</script>
<script setup>
debugger;
// oxlint-disable-next-line no-new-wrappers, no-debugger
const s = new String(a);
</script>
