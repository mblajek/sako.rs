// Wygenerowane przez web/make-examples.mjs z tests/from-books/programy/ i examples/. Nie edytuj ręcznie.
var SAKO_EXAMPLES = [
 {
  "id": "jl-106-przyklad01",
  "title": "JL-106: iloczyn i iloraz (czytaj, drukuj)",
  "source": "p:sako,program,zako;\nwy:0=pdw(dx,ddx1);\nt:przyklad nr 1.\ntranslacja\nrozdzial:0\nblok(0):a,b,c,z\n1)czytaj:a,b,c\nz=a◊b/c\nlinia 5\ntekst:\nz=\ndrukuj(4.5):z\nstop 1\nkoniec:0",
  "data": "2.1535\n1.54\n100.25"
 },
 {
  "id": "jl-110-przyklad02",
  "title": "JL-110: przykład 2",
  "source": "p:sako,program,zako;\nwy:0=pdw(dx,ddx1);\nt:przyklad nr 2.\nchowaj slowniki\npost mortem:60\ntranslacja\nrozdzial:0\ncalkowite:n,k\nblok(0):n,a,b,c\nblok(999):z\n111a)k=0\nczytaj:n\nn=n-1\n17)czytaj:a,b,c\nz(k)=a◊b/c\nk=k+1\ngdy k]n:11,inaczej 17\n11)strona\ntekst wierszy 1:\nw a r t o s c i   z b i o r u   z\nlinia 3\n*1)drukuj(5.3):z(k)\nlinia\npowtorz od 1:k=0(1)n\nstop 111a\nkoniec:0",
  "data": "3\n4.1\n5\n3.1\n1.2\n5.02\n3.5\n1\n2.5\n3"
 },
 {
  "id": "jl-143-przyklad10",
  "title": "JL-143: podprogram i tabela kątów",
  "source": "p:sako,program,zako;\nwy:0=pdw(dx,ddx1);\nt:przyklad nr 10.\nchowaj slowniki\npost mortem:59\ntranslacja\nrozdzial:123\ncalkowite:alfa,beta,gama\nblok(0):r,pi,obw,fi,luk\nblok(0):alfa,beta,gama\n100)strona\nlinia 2\ntekst wierszy 1:\nt a b l i c o w a n i e  f u n k c j i  k a t =f(luku)\nlinia 3\npi=3.141592654\nczytaj:r\nobw=2◊pi◊r\ntekst wierszy 1:\n        luk[m]     stopnie     minuty     sekundy\n*1)fi=luk/r\n(alfa,beta,gama)=rad(fi)\ndrukuj(10.2):luk\ndrukuj(10):alfa,beta,gama\nlinia\npowtorz od 1:luk=0.(1.)obw\nstop 100\npodprogram:(st,min,sek)=rad(beta)\ncalkowite:st,min,sek\nbtst=(180/3.141592654)◊beta\nst=ent(btst)\nbtm=(btst-st)◊60\nmin=ent(btm)\nsek=ent((btm-min)◊60+0.5)\nwroc\nkoniec:123",
  "data": "2.5"
 },
 {
  "id": "sb-070-silnia",
  "title": "SB-70: silnia (podprogram, powtórz)",
  "source": "WYJSCIE:O=PDW(DW,DDW1);\nPROBLEM:SAKO,PROGRAM.\n\nTRANSLACJA\n\nCALKOWITE:N,M,C,SILNIA\nCZYTAJ:N,M\nC=SILNIA(N)/(SILNIA(M)◊SILNIA(N-M))\nDRUKUJ(10):C\nSTOP NASTEPNY\nPODPROGRAM;SILNIA(K)\nCAŁKOWITE:SILNIA,K,I,J\n*)GDY I=0:NASTEPNY,INACZEJ 1\nJ=1\nSKOCZ DO 2\n1)J=J◊I\n2)POWTORZ:I=0(1)K\nSILNIA()=J\nWROC\nKONIEC:O",
  "data": "10\n3"
 },
 {
  "id": "sb-022-rownanie-kwadratowe",
  "title": "SB-22: równanie kwadratowe",
  "source": "WYJSCIE:O=PDW(DW,DDW1) ;\nPROBLEM:SAKO,PROGRAM.\n\nNIWELUJ NADMIARY:TAK\nTRANSLACJA\n\nA = 1\nB = -3\nC = 2\nDELTA = B*2 - 4◊A◊C\nX1 = (-B - PWK(DELTA)) / (2◊A)\nX2 = (-B + PWK(DELTA)) / (2◊A)\nDRUKUJ (2.3) : X1, X2\nSTOP NASTEPNY\nKONIEC:O",
  "data": ""
 },
 {
  "id": "wstawka",
  "title": "Wstawka SAS: kod maszynowy ZAM-41",
  "source": "K) suma kwadratow 0..4 we wstawce SAS\nCALKOWITE : N,S,A,I\nBLOK (4) : A\nN = 4\n*) A (I) = I ◊ I\nPOWTORZ : I = 0(1)N\nX = 1.5\nY = 2.25\nS = 0\nJEZYK SAS : A,N,S,X,Y,R\n  UMB N\n  UMA S\nPETL) DOA A +\n  SOB PETL\n  PZA S\n  UAD X\n  DOZ Y\n  PAD R\nJEZYK SAKO\nTEKST :\nSUMA\nDRUKUJ (3) : S\nLINIA\nTEKST :\nX+Y\nDRUKUJ (1,3) : R\nLINIA\nSTOP NASTEPNY\nKONIEC",
  "data": ""
 }
];
