# fish completion for finaltree
complete -c finaltree -n '__fish_use_subcommand' -a 'fingerprint' -d 'fingerprint subcommand'
complete -c finaltree -n '__fish_use_subcommand' -a 'stamp' -d 'stamp subcommand'
complete -c finaltree -n '__fish_use_subcommand' -a 'verify' -d 'verify subcommand'
complete -c finaltree -n '__fish_seen_subcommand_from fingerprint stamp verify' -l 'generated' -r -d 'Glob pattern for generated artifacts'
complete -c finaltree -n '__fish_seen_subcommand_from stamp' -l 'log' -r -d 'Stamped log output path'
complete -c finaltree -s h -d 'Print usage help'
complete -c finaltree -l 'help' -d 'Print usage help'
