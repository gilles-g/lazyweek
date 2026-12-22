Output "demo/var/record/demo.gif"

Require lazyweek

Set Shell "bash"
Set FontSize 15
Set Width 1200
Set Height 720
Set Padding 18
Set Framerate 20
Set TypingSpeed 60ms
Set Theme "Catppuccin Mocha"

Hide
Type "export PS1='\[\e[36m\]demo\[\e[0m\] $ ' && clear" Enter
Sleep 500ms
Show

Type "lazyweek" Sleep 400ms Enter
Wait+Screen /12 weeks/
Sleep 2.5s

Right Sleep 2s

Down Sleep 1.8s
Down Sleep 1.8s
Right Sleep 1.3s
Right Sleep 1.3s
Left Sleep 600ms
Left Sleep 1s

Enter Sleep 900ms
Enter Sleep 1.8s
Down Sleep 700ms
Enter Sleep 2s
Escape Sleep 800ms
Escape Sleep 1.5s

Type "+" Sleep 2.5s
Type "?" Sleep 2.5s
Type "?" Sleep 600ms
Type "t" Sleep 1.5s
Type "q" Sleep 1s
