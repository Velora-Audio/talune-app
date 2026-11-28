export type AcaoMenu =
  | { tipo: 'entrar' }
  | { tipo: 'sair' }
  | { tipo: 'irPara'; rota: string }
  | { tipo: 'alternarReproducao' }
  | { tipo: 'proxima' }
  | { tipo: 'anterior' }
  | { tipo: 'alternarBarraLateral' };

export interface ItemMenuModelo {
  id: string;
  rotulo: string;
  desabilitado: boolean;
  marcado: boolean;
  acao: AcaoMenu;
}

export interface SubmenuModelo {
  titulo: string;
  itens: ItemMenuModelo[];
}

export interface EstadoMenuApp {
  logada: boolean;
  tocando: boolean;
  temFaixa: boolean;
  recolhida: boolean;
}

export interface AcoesMenuApp {
  entrar: () => void;
  sair: () => void;
  irPara: (rota: string) => void;
  alternarReproducao: () => void;
  proxima: () => void;
  anterior: () => void;
  alternarBarraLateral: () => void;
}

export interface DestinoMenu {
  rota: string;
  rotulo: string;
}

export const ROTAS_MENU: DestinoMenu[] = [
  { rota: '/', rotulo: 'Música' },
  { rota: '/explore', rotulo: 'Explorar' },
  { rota: '/feed', rotulo: 'Feed' },
  { rota: '/library', rotulo: 'Biblioteca' },
  { rota: '/settings', rotulo: 'Ajustes' },
];

interface ExtrasItem {
  desabilitado?: boolean;
  marcado?: boolean;
}

function item(id: string, rotulo: string, acao: AcaoMenu, extras: ExtrasItem = {}): ItemMenuModelo {
  return {
    id,
    rotulo,
    desabilitado: extras.desabilitado ?? false,
    marcado: extras.marcado ?? false,
    acao,
  };
}

export function rotuloReproducao(tocando: boolean): string {
  return tocando ? 'Pausar' : 'Tocar';
}

export function rotuloBarraLateral(recolhida: boolean): string {
  return recolhida ? 'Expandir barra lateral' : 'Recolher barra lateral';
}

export function construirMenu(estado: EstadoMenuApp): SubmenuModelo[] {
  return [
    {
      titulo: 'Sessão',
      itens: [
        item('entrar', 'Entrar com TIDAL', { tipo: 'entrar' }, { desabilitado: estado.logada }),
        item('sair', 'Sair', { tipo: 'sair' }, { desabilitado: !estado.logada }),
      ],
    },
    {
      titulo: 'Ir para',
      itens: ROTAS_MENU.map((destino) =>
        item(`ir-${destino.rota}`, destino.rotulo, { tipo: 'irPara', rota: destino.rota }),
      ),
    },
    {
      titulo: 'Reprodução',
      itens: [
        item(
          'transporte-alternar',
          rotuloReproducao(estado.tocando),
          { tipo: 'alternarReproducao' },
          { desabilitado: !estado.temFaixa },
        ),
        item('transporte-proxima', 'Próxima', { tipo: 'proxima' }, { desabilitado: !estado.temFaixa }),
        item('transporte-anterior', 'Anterior', { tipo: 'anterior' }, { desabilitado: !estado.temFaixa }),
      ],
    },
    {
      titulo: 'Ver',
      itens: [
        item(
          'barra-lateral',
          rotuloBarraLateral(estado.recolhida),
          { tipo: 'alternarBarraLateral' },
          { marcado: estado.recolhida },
        ),
      ],
    },
  ];
}
