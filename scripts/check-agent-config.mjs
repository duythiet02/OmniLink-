#!/usr/bin/env node
// Validate the Antigravity customization layout and frontmatter.
// Checks: AGENTS.md, .agents/rules/*.md, .agents/skills/*/SKILL.md, .agents/agents/*.md.
// Exits non-zero on any error. No external dependencies.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const TRIGGERS = new Set(['always_on', 'model_decision', 'glob', 'manual']);
const MODELS = new Set(['inherit', 'flash', 'pro']);
const POLICIES = new Set(['off', 'auto', 'eager', 'sandbox']);
const TOOLS = new Set([
  'read_file', 'edit_file', 'write_file', 'list_dir', 'search', 'apply_patch',
  'run_command', 'send_message', 'invoke_subagent', 'define_subagent',
  'browser', 'web_fetch', 'web_search',
]);

const errors = [];
const notes = [];

function asString(value) {
  if (Array.isArray(value)) return value.join(', ');
  return value === undefined || value === null ? '' : String(value);
}

function frontmatter(file) {
  const text = fs.readFileSync(file, 'utf8');
  if (!text.startsWith('---')) return null;
  const end = text.indexOf('\n---', 3);
  if (end === -1) return null;
  const block = text.slice(3, end).trim();
  const data = {};
  let current = null;
  for (const raw of block.split(/\r?\n/)) {
    const item = /^\s*-\s+(.*)$/.exec(raw);
    if (item && current) {
      if (!Array.isArray(data[current])) data[current] = [];
      data[current].push(item[1].trim().replace(/^["']|["']$/g, ''));
      continue;
    }
    const m = /^([A-Za-z0-9_-]+):\s*(.*)$/.exec(raw.trim());
    if (!m) continue;
    const key = m[1];
    const value = m[2].trim();
    current = key;
    if (value === '') {
      data[key] = [];
    } else if (value.startsWith('[') && value.endsWith(']')) {
      data[key] = value
        .slice(1, -1)
        .split(',')
        .map((s) => s.trim().replace(/^["']|["']$/g, ''))
        .filter(Boolean);
    } else {
      data[key] = value.replace(/^["']|["']$/g, '');
    }
  }
  return data;
}

function listDirs(dir) {
  if (!fs.existsSync(dir)) return [];
  return fs.readdirSync(dir, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name);
}

function listFiles(dir) {
  if (!fs.existsSync(dir)) return [];
  return fs.readdirSync(dir, { withFileTypes: true }).filter((f) => f.isFile()).map((f) => f.name);
}

// --- rules ---
const rulesDir = path.join(ROOT, '.agents', 'rules');
const nestedRuleDirs = listDirs(rulesDir);
if (nestedRuleDirs.length) {
  errors.push(`.agents/rules has nested directories (ignored by Antigravity): ${nestedRuleDirs.join(', ')}`);
}
const ruleFiles = listFiles(rulesDir).filter((f) => f.endsWith('.md'));
if (ruleFiles.length === 0) notes.push('no .agents/rules/*.md found (allowed)');

let alwaysOnBytes = 0;
for (const name of ruleFiles) {
  const file = path.join(rulesDir, name);
  const fm = frontmatter(file);
  if (!fm) { errors.push(`rule ${name}: missing YAML frontmatter`); continue; }
  const trigger = asString(fm.trigger);
  if (!trigger) { errors.push(`rule ${name}: missing 'trigger'`); continue; }
  if (!TRIGGERS.has(trigger)) { errors.push(`rule ${name}: invalid trigger '${trigger}'`); continue; }
  if (trigger === 'model_decision' && !asString(fm.description)) {
    errors.push(`rule ${name}: model_decision requires 'description'`);
  }
  if (trigger === 'glob' && !asString(fm.globs || fm.glob)) {
    errors.push(`rule ${name}: glob requires 'globs'`);
  }
  const size = fs.statSync(file).size;
  if (size > 24000) notes.push(`rule ${name}: ${size} bytes (>24 KB, will be truncated)`);
  if (trigger === 'always_on') alwaysOnBytes += size;
}

const agentsMd = path.join(ROOT, 'AGENTS.md');
if (!fs.existsSync(agentsMd)) {
  errors.push('AGENTS.md is missing at the repository root');
} else {
  alwaysOnBytes += fs.statSync(agentsMd).size;
  if (alwaysOnBytes > 80000) {
    notes.push(`always_on budget ~${Math.round(alwaysOnBytes / 4)} tokens (near/over 20k; detail may be demoted)`);
  }
}

if (fs.existsSync(path.join(ROOT, '.agent'))) {
  notes.push('legacy .agent/ directory found (prefer .agents/)');
}

// --- skills ---
const skillsDir = path.join(ROOT, '.agents', 'skills');
const skillDirs = listDirs(skillsDir);
let customizationBytes = 0;
for (const dir of skillDirs) {
  const file = path.join(skillsDir, dir, 'SKILL.md');
  if (!fs.existsSync(file)) { errors.push(`skill ${dir}: missing SKILL.md`); continue; }
  const fm = frontmatter(file);
  if (!fm) { errors.push(`skill ${dir}: missing YAML frontmatter`); continue; }
  const name = asString(fm.name);
  const description = asString(fm.description);
  if (!description) errors.push(`skill ${dir}: missing 'description'`);
  if (name && name !== dir) {
    errors.push(`skill ${dir}: name '${name}' must equal the folder name`);
  }
  if (name && !/^[a-z0-9]+(-[a-z0-9]+)*$/.test(name)) {
    errors.push(`skill ${dir}: name should be lowercase kebab-case`);
  }
  if (description.length > 1024) notes.push(`skill ${dir}: description >1024 chars`);
  const text = fs.readFileSync(file, 'utf8');
  const size = Buffer.byteLength(text);
  const lines = text.split(/\r?\n/).length;
  if (size > 46080) notes.push(`skill ${dir}: ${size} bytes (>46 KB read ceiling)`);
  if (lines > 800) notes.push(`skill ${dir}: ${lines} lines (>800 line read ceiling)`);
  customizationBytes += Buffer.byteLength(`${name || dir} ${description} .agents/skills/${dir}/SKILL.md`);
}

// --- custom agents ---
const agentsDir = path.join(ROOT, '.agents', 'agents');
const agentFiles = listFiles(agentsDir).filter((f) => f.endsWith('.md'));
for (const name of agentFiles) {
  const file = path.join(agentsDir, name);
  const fm = frontmatter(file);
  if (!fm) { errors.push(`agent ${name}: missing YAML frontmatter`); continue; }
  const agentName = asString(fm.name);
  const description = asString(fm.description);
  if (!agentName) errors.push(`agent ${name}: missing 'name'`);
  if (!description) errors.push(`agent ${name}: missing 'description'`);
  const model = asString(fm.model) || 'inherit';
  if (!MODELS.has(model)) errors.push(`agent ${name}: invalid model '${model}' (inherit|flash|pro)`);
  const policy = asString(fm.commandExecutionPolicy) || 'sandbox';
  if (!POLICIES.has(policy)) {
    errors.push(`agent ${name}: invalid commandExecutionPolicy '${policy}' (off|auto|eager|sandbox)`);
  }
  for (const flag of ['mainAgent', 'subagent']) {
    const value = asString(fm[flag]);
    if (value && value !== 'true' && value !== 'false') {
      errors.push(`agent ${name}: '${flag}' must be true or false`);
    }
  }
  if (Array.isArray(fm.tools)) {
    for (const tool of fm.tools) {
      if (!TOOLS.has(tool)) {
        notes.push(`agent ${name}: unknown tool '${tool}' (known issue: may hang; verify exact name)`);
      }
    }
  }
  customizationBytes += Buffer.byteLength(`${agentName} ${description} .agents/agents/${name}`);
}

if (customizationBytes > 72000) {
  notes.push(`customization budget ~${Math.round(customizationBytes / 4)} tokens (near/over 20k; largest entries may be evicted)`);
}

// --- report ---
for (const n of notes) console.log(`note: ${n}`);
if (errors.length) {
  for (const e of errors) console.error(`error: ${e}`);
  console.error(`\nagent-config: ${errors.length} error(s)`);
  process.exit(1);
}
console.log(
  `agent-config: ok (${ruleFiles.length} rules, ${skillDirs.length} skills, ${agentFiles.length} agents)`,
);
