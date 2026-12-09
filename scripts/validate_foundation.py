"""No-network structural validation for Phase 01 assets."""
from pathlib import Path
import json
import os
import re
import tomllib

root = Path(__file__).resolve().parents[1]
errors = []
def project_files(suffix=None):
    excluded = {'target','graphify-out','.git','.tools','.archify','.venv','node_modules'}
    for base, dirs, names in os.walk(root):
        dirs[:] = [name for name in dirs if name not in excluded]
        for name in names:
            p = Path(base) / name
            if suffix is None or p.suffix == suffix:
                yield p

def check(ok, message):
    if not ok: errors.append(message)

needed = ['AGENTS.md','README.md','CONTRIBUTING.md','SECURITY.md','CHANGELOG.md','Cargo.toml','Cargo.lock',
          'docs/requirements/MASTER_PRD.md','docs/architecture/SYSTEM_ARCHITECTURE.md',
          'docs/security/THREAT_MODEL.md','docs/security/MEDICAL_SAFETY.md',
          'docs/handovers/PHASE_01_HANDOVER.md']
for name in needed: check((root/name).is_file(), f'missing {name}')

for p in project_files('.toml'):
    try: tomllib.loads(p.read_text(encoding='utf-8'))
    except Exception as exc: errors.append(f'bad TOML {p.relative_to(root)}: {exc}')
for p in project_files('.json'):
    try: json.loads(p.read_text(encoding='utf-8'))
    except Exception as exc: errors.append(f'bad JSON {p.relative_to(root)}: {exc}')

skills = list((root/'.agents/skills').glob('*/SKILL.md'))
check(len(skills)==18, f'expected 18 skills, found {len(skills)}')
for p in skills:
    s=p.read_text(encoding='utf-8')
    check(bool(re.match(r'^---\nname: [a-z0-9-]+\ndescription: .+\n---\n',s)),f'bad frontmatter {p}')
    for word in ('Activate','Required inputs','Workflow','Verification','Failure handling','Output'):
        check(word in s,f'missing {word} in {p}')

agents=list((root/'.codex/agents').glob('*.toml'))
check(len(agents)==8,f'expected 8 agents, found {len(agents)}')
for p in agents:
    data=tomllib.loads(p.read_text(encoding='utf-8'))
    check(all(data.get(k) for k in ('name','description','developer_instructions')),f'incomplete agent {p}')

hooks=json.loads((root/'.codex/hooks.json').read_text(encoding='utf-8')).get('hooks',{})
for event in ('SessionStart','PreToolUse','PostToolUse','Stop'):
    check(event in hooks,f'missing hook {event}')

for name, key in [('subsystems','subsystem'),('connectors','connector'),('providers','provider')]:
    rows=tomllib.loads((root/f'registry/{name}.toml').read_text(encoding='utf-8')).get(key,[])
    ids=[row['id'] for row in rows]
    check(len(ids)==len(set(ids)),f'duplicate {name} id')
    if name == 'subsystems':
        for row in rows:
            check(row.get('display_name') == f"Mitra {row['id'].title()}",f'invalid Mitra display name: {row["id"]}')

for p in (root/'docs').rglob('*.md'):
    content=p.read_text(encoding='utf-8')
    for link in re.findall(r'\[[^\]]+\]\(([^)#]+)(?:#[^)]*)?\)',content):
        if '://' not in link and not link.startswith('#'):
            check((p.parent/link).exists(),f'broken link {p.relative_to(root)} -> {link}')

for p in project_files():
    if p == Path(__file__).resolve(): continue
    if p.suffix not in ('.toml','.json','.md','.rs','.ps1','.py','.yml','.yaml'): continue
    s=p.read_text(encoding='utf-8',errors='ignore')
    check(not re.search(r'(?i)(?<!open)jarvis',s),f'old project name in {p.relative_to(root)}')
    check(not re.search(r'(?i)(?:sk-[A-Za-z0-9]{20,}|ghp_[A-Za-z0-9]{20,}|-----BEGIN PRIVATE KEY-----)',s),f'possible credential in {p.relative_to(root)}')

if errors:
    for error in errors: print('FAIL:',error)
    raise SystemExit(1)
print(f'Foundation structure passed: {len(skills)} skills, {len(agents)} agents, registries, links and secret patterns')
