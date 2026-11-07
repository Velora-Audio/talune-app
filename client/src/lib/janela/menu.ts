import { LogicalPosition } from '@tauri-apps/api/dpi';
import { CheckMenuItem, Menu, MenuItem, Submenu } from '@tauri-apps/api/menu';
import type { AcaoMenu, AcoesMenuApp, ItemMenuModelo, SubmenuModelo } from './menuApp';

export interface PontoMenu {
  x: number;
  y: number;
}

export interface ModeloMenuApp {
  secoes: SubmenuModelo[];
  acoes: AcoesMenuApp;
}

let aberto: Menu | null = null;

function executar(acao: AcaoMenu, acoes: AcoesMenuApp): void {
  switch (acao.tipo) {
    case 'entrar':
      acoes.entrar();
      return;
    case 'sair':
      acoes.sair();
      return;
    case 'irPara':
      acoes.irPara(acao.rota);
      return;
    case 'alternarReproducao':
      acoes.alternarReproducao();
      return;
    case 'proxima':
      acoes.proxima();
      return;
    case 'anterior':
      acoes.anterior();
      return;
    case 'alternarBarraLateral':
      acoes.alternarBarraLateral();
      return;
  }
}

function criarItem(item: ItemMenuModelo, acoes: AcoesMenuApp): Promise<MenuItem | CheckMenuItem> {
  const aoAcionar = (): void => executar(item.acao, acoes);
  if (item.acao.tipo === 'alternarBarraLateral') {
    return CheckMenuItem.new({
      id: item.id,
      text: item.rotulo,
      enabled: !item.desabilitado,
      checked: item.marcado,
      action: aoAcionar,
    });
  }
  return MenuItem.new({
    id: item.id,
    text: item.rotulo,
    enabled: !item.desabilitado,
    action: aoAcionar,
  });
}

async function montar(modelo: ModeloMenuApp): Promise<Menu> {
  const secoes: Submenu[] = [];
  for (const secao of modelo.secoes) {
    const itens = await Promise.all(secao.itens.map((item) => criarItem(item, modelo.acoes)));
    secoes.push(await Submenu.new({ text: secao.titulo, items: itens }));
  }
  return Menu.new({ items: secoes });
}

export async function abrirMenuApp(modelo: ModeloMenuApp, ponto: PontoMenu | null): Promise<void> {
  await fecharMenuApp();
  const menu = await montar(modelo);
  aberto = menu;
  try {
    if (ponto) await menu.popup(new LogicalPosition(ponto.x, ponto.y));
    else await menu.popup();
  } catch (erro) {
    await fecharMenuApp();
    throw erro;
  }
}

export async function fecharMenuApp(): Promise<void> {
  const menu = aberto;
  aberto = null;
  if (menu !== null) {
    try {
      await menu.close();
    } catch {
      return;
    }
  }
}
