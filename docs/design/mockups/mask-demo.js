'use strict';

// Unitless rectangle and test points, independent of both archived studies.
const excludedSquare = { left: 1, right: 3, bottom: 1, top: 3 };
const pointA = { x: 4, y: 2 };
const testPoints = {
  missing: { x: 2, y: 2 },
  inside: { x: 2, y: 2 },
  edge: { x: 3, y: 2 },
  outside: { x: 4, y: 2 }
};

function classifyPoint({ x, y }, mask) {
  if (!mask) return 'missing';
  const { left, right, bottom, top } = mask;
  if (x < left || x > right || y < bottom || y > top) return 'outside';
  if (x === left || x === right || y === bottom || y === top) return 'edge';
  return 'inside';
}

const descriptions = {
  missing: 'unverified (exclusion mask unavailable)',
  inside: 'excluded (inside the mask)',
  edge: 'excluded (on the mask edge)',
  outside: 'outside the excluded square'
};

const maskCase = document.querySelector('#mask-case');
const outcome = document.querySelector('#mask-outcome');

function updateMaskCheck() {
  const mask = maskCase.value === 'missing' ? null : excludedSquare;
  const a = classifyPoint(pointA, mask);
  const b = classifyPoint(testPoints[maskCase.value], mask);
  const decision = a === 'outside' && b === 'outside'
    ? 'Synthetic pair passes the mask check. Other validity checks still apply.'
    : 'Synthetic pair blocked from comparison.';
  outcome.textContent = `A: ${descriptions[a]}. B: ${descriptions[b]}. ${decision}`;
}

maskCase.addEventListener('change', updateMaskCheck);
updateMaskCheck();
