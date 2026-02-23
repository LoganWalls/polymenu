#!/usr/bin/env nu

# Read a `.desktop` file as structured data
def main [
  path?: path # The `.desktop` file to read (defaults to STDIN)
] {
  let input = if ($path | is-not-empty) { cat $path } else { $in }
  $input 
  | lines 
  | each {
    |line| 
      if ($line =~ "^\\[.+\\]$") { 
        $line | str replace ' ' '' 
      } else { 
        $line | str replace -r '^(.+)=(.+)$' '$1 = "$2"' 
      }
  } 
  | str join "\n" 
  | from toml 
  | get DesktopEntry
}
