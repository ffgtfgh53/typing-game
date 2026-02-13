"""Transform a wordlist text file into a sqlite database

Usage: python format_wordlist.py [<options>] <input file> [<output file>]

<input file>
    file to convert

<output file> 
    output file of the sqlite database
    defaults to <input file> with '-processed.sqlite' appended

<options>
    action to take when output file already exists
    -o  --overwrite overwrite the existing file if the output file exists
    -a  --append    append to the existing file if the output file exists (default)
    -e  --error     throw an error and stop if the output file exists
"""

import re
import sqlite3
import sys

from enum import Enum
from pathlib import Path
from math import log

class Option(Enum):
    "Options for the program"
    OVERWRITE = '-o'
    APPEND = '-a'
    ERROR = '-e'

args, option = [], Option.APPEND
for i in sys.argv[1:]:
    try:
        if i[0] == '-':
            if i[1] == '-':
                option = getattr(Option, i[2:].upper())
            else:
                option = Option(i)
        else:
            args.append(i)
    except (ValueError, AttributeError):
        sys.exit(f"Error: Invalid argument '{i}'")


filepath, resultpath, *_ = args + ['', '']
if not filepath:
    print('format_wordlist.py: ' + __doc__)
    sys.exit()
filepath = Path(filepath)
if resultpath:
    resultpath = Path(resultpath)
else:
    resultpath = filepath.with_stem(filepath.stem + '-processed').with_suffix('.sqlite')
if not filepath.exists():
    sys.exit(f"Error: file {filepath} not found")
if resultpath.exists():
    if option == Option.ERROR:
        sys.exit(f"Error: output file {resultpath} already exists")
    elif option == Option.OVERWRITE:
        resultpath.unlink()

def process_line(wordline: str) -> tuple(int, str):
    "Format the line and compute its difficulty"
    wordline = wordline.rstrip().replace(' ', '')
    length = len(wordline)
    difficulty = int(3*log(length) + length**2/50) #Discard non-integer portion
    if re.match(r"^[^a-zA-Z0-9]+$", wordline):
        difficulty += 3
    if re.match(r"[A-Z]", wordline):
        difficulty += 2
    if re.match(r"[0-9]", wordline):
        difficulty += 1
    return wordline, length, difficulty

with sqlite3.connect(resultpath) as conn:
    conn.execute("""
        CREATE TABLE IF NOT EXISTS "WORDS" (
            "WORD" TEXT NOT NULL UNIQUE,
            "LENGTH" INTEGER NOT NULL,
            "DIFFICULTY" INTEGER NOT NULL,
            PRIMARY KEY("WORD")
        );""")
    conn.commit()
    cur = conn.cursor()
    with filepath.open(encoding="utf-8") as f:
        for line in f:
            try:
                cur.execute("""
                INSERT INTO WORDS VALUES (?, ?, ?)
                """, process_line(line))
            except sqlite3.IntegrityError:
            #Duplicate word
                continue
    conn.commit()
