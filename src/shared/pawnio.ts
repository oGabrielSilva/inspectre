/** ID do pacote oficial do PawnIO no winget (publisher namazso), conferido com `winget show`. */
export const PAWNIO_WINGET_ID = 'namazso.PawnIO';

export const PAWNIO_INSTALL_COMMAND = `winget install --id ${PAWNIO_WINGET_ID} --exact`;
export const PAWNIO_UNINSTALL_COMMAND = `winget uninstall --id ${PAWNIO_WINGET_ID} --exact`;
