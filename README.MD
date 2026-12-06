### MODO DE EXECUCAO

Foi-se utilizado o `Rust 1.100` e o `Cargo`. Portanto, a compilação é feita com:

`cargo run <aquivo.dat> <alcance> <saida.dot>`

Apos isso, caso tenha graphviz, utlize o comando para gerar um PDF para vizualizar o grafo:

`dot -Tpdf saida.dot -o saida.pdf`

FootNote: Sobre o graphviz, no linux use o gerenciador de pacotes padrao da sua distribuição:
Ex: 
   * Arch Linux `sudo pacman -S graphviz`
   * Ubuntu/Debian `sudo apt-get install graphviz`
   * Fedora/RHEL/CentOS/Rocky `sudo dnf install graphviz`
   * MacOS `brew install graphviz`
   * Windows (Chocolatey) `choco install graphviz`