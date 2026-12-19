/**
 * The step of the heatmap for a correctness, a share of cases passed: 4, the
 * full yellow, from 95%; 3 from 90%; 2 from 80%; 1 from 70%; 0, the darkest,
 * under 70%. The models pass most cases, so the steps are close at the top.
 */
export default function correctnessStep(share: number): 0 | 1 | 2 | 3 | 4 {
  if (share >= 0.95) {
    return 4;
  }
  if (share >= 0.9) {
    return 3;
  }
  if (share >= 0.8) {
    return 2;
  }
  if (share >= 0.7) {
    return 1;
  }
  return 0;
}
