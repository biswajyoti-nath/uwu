import os,tempfile,subprocess,pexpect,sys
for shell in ['zsh','bash']:
 with tempfile.TemporaryDirectory() as root:
  e=dict(os.environ,HOME=root,SHELL='/bin/'+shell,TERM='dumb',LC_ALL='C.UTF-8',PS1='U> ',HISTFILE='/dev/null',PATH='/usr/bin:/bin')
  for k in ['ZDOTDIR','DISPLAY','WAYLAND_DISPLAY']:e.pop(k,None)
  subprocess.run(['sh','Install.sh'],env=e,check=True,stdout=subprocess.DEVNULL)
  subprocess.run(['git','init','-q',root],check=True)
  z=pexpect.spawn(shell,['-i'],env=e,cwd=root,encoding='utf8',timeout=12)
  z.logfile=sys.stdout
  z.sendline('PS1="U> "; unsetopt beep 2>/dev/null || true')
  z.expect_exact('U> ');z.sendline('gti statos --short');z.expect('(?i)(not found|no such file)');z.expect_exact('U> ')
  z.sendline('pwease');z.expect_exact('→  git status --short');z.expect_exact('U> ')
  z.sendline('pwease');z.expect('did not fail');z.expect_exact('U> ')
  z.sendline('uwu --mode gentleman');z.expect('Saved mode');z.expect_exact('U> ')
  z.sendline('git statos');z.expect('not a git command');z.expect_exact('U> ')
  z.sendline('heavens');z.expect('On branch');z.expect_exact('U> ')
  z.sendline('gti add foo');z.expect('(?i)(not found|no such file)');z.expect_exact('U> ')
  z.sendline('heavens');z.expect_exact('[y/N]');z.sendline('n');z.expect('Cancelled')
  z.sendline('uwu --mode tsundere');z.expect('Saved mode');z.expect_exact('U> ')
  z.sendline('gti statos');z.expect('(?i)(not found|no such file)');z.expect_exact('U> ')
  z.sendline('pwease');z.expect('On branch');z.expect_exact('U> ')
  z.close()
