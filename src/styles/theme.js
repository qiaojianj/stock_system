export const themeOverrides = {
  common: {
    primaryColor: '#18a058',
    primaryColorHover: '#36ad6a',
    primaryColorPressed: '#0c7a43',
    primaryColorSuppl: '#18a058',
    successColor: '#18a058',
    warningColor: '#f0a020',
    errorColor: '#d03050',
    infoColor: '#2080f0',
    borderRadius: '8px',
    borderRadiusSmall: '4px',
    fontWeight: '400',
    fontWeightStrong: '600',
    fontSize: '14px',
    fontSizeSmall: '12px',
    fontSizeMedium: '14px',
    fontSizeLarge: '16px',
    fontSizeHuge: '20px'
  },
  Layout: {
    color: 'var(--c-bg)',
    headerColor: 'var(--c-bg-header)',
    siderColor: 'var(--c-bg-sidebar)',
    siderBorderColor: 'var(--c-border)',
    headerColorModal: 'var(--c-bg-header)',
    bodyColor: 'var(--c-bg)'
  },
  Menu: {
    itemColorActive: 'var(--c-primary-faded)',
    itemColorActiveHover: 'var(--c-primary-faded)',
    itemTextColorActive: 'var(--c-primary)',
    itemIconColorActive: 'var(--c-primary)',
    borderRadius: '6px',
    itemHeight: '44px',
    arrowColorActive: 'var(--c-primary)',
    groupTextColor: 'var(--c-text-secondary)',
    itemTextColor: 'var(--c-text-base)',
    itemIconColor: 'var(--c-text-secondary)',
    itemColorHover: 'rgba(0,0,0,0.04)'
  },
  Card: {
    borderRadius: 'var(--radius-md)',
    paddingMedium: '24px',
    color: 'var(--c-bg-card)',
    borderColor: 'var(--c-border)',
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '600',
    closeColor: 'var(--c-text-secondary)',
    closeColorHover: 'var(--c-text-base)'
  },
  Button: {
    borderRadius: '8px',
    borderRadiusSmall: '6px',
    fontSize: '14px',
    fontSizeSmall: '12px',
    fontSizeLarge: '16px',
    heightMedium: '36px',
    heightSmall: '30px',
    heightLarge: '42px',
    fontWeight: '500',
    fontWeightStrong: '600',
    textColor: 'var(--c-text-base)',
    textColorPrimary: '#fff',
    textColorHoverPrimary: '#fff',
    colorPrimary: 'var(--c-primary)',
    colorHoverPrimary: 'var(--c-primary-hover)',
    colorPressedPrimary: 'var(--c-primary-pressed)',
    borderPrimary: 'var(--c-primary)',
    borderHoverPrimary: 'var(--c-primary-hover)',
    borderPressedPrimary: 'var(--c-primary-pressed)',
    rippleColor: 'rgba(24, 160, 88, 0.2)'
  },
  Input: {
    borderRadius: '8px',
    border: 'var(--c-border)',
    borderHover: 'var(--c-primary)',
    borderFocus: 'var(--c-primary)',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    placeholderColor: 'var(--c-text-tertiary)',
    heightMedium: '36px',
    heightSmall: '30px',
    heightLarge: '42px',
    fontSizeMedium: '14px',
    caretColor: 'var(--c-primary)'
  },
  Select: {
    borderRadius: '8px',
    menuBorderRadius: '8px',
    border: 'var(--c-border)',
    borderHover: 'var(--c-primary)',
    borderFocus: 'var(--c-primary)',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    menuColor: 'var(--c-bg-elevated)',
    menuBoxShadow: 'var(--shadow-md)'
  },
  DataTable: {
    borderRadius: '8px',
    thColor: 'var(--c-bg)',
    thTextColor: 'var(--c-text-secondary)',
    thFontWeight: '600',
    tdColor: 'var(--c-bg-card)',
    tdTextColor: 'var(--c-text-base)',
    tdColorStriped: 'rgba(0,0,0,0.02)',
    borderColor: 'var(--c-border)',
    thButtonColorHover: 'var(--c-primary-faded)',
    thIconColor: 'var(--c-text-tertiary)',
    thIconColorActive: 'var(--c-primary)',
    paginationColor: 'var(--c-text-base)'
  },
  Modal: {
    borderRadius: '12px',
    color: 'var(--c-bg-card)',
    boxShadow: 'var(--shadow-lg)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '600',
    closeColor: 'var(--c-text-secondary)',
    closeColorHover: 'var(--c-text-base)'
  },
  Tag: {
    borderRadius: '6px',
    heightMedium: '26px'
  },
  Divider: {
    titleTextColor: 'var(--c-text-base)',
    color: 'var(--c-border)'
  },
  Form: {
    labelTextColor: 'var(--c-text-base)',
    labelFontWeight: '500',
    feedbackTextColor: 'var(--c-error)',
    feedbackPadding: '4px 0 0 0'
  },
  Statistic: {
    labelTextColor: 'var(--c-text-secondary)',
    valueTextColor: 'var(--c-text-base)'
  },
  Notification: {
    borderRadius: '8px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)'
  },
  Message: {
    borderRadius: '8px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)'
  },
  Tooltip: {
    borderRadius: '6px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)'
  },
  Checkbox: {
    checkMarkColor: '#fff',
    colorChecked: 'var(--c-primary)',
    colorCheckedHover: 'var(--c-primary-hover)',
    borderChecked: 'var(--c-primary)',
    borderCheckedHover: 'var(--c-primary-hover)',
    textColor: 'var(--c-text-base)',
    sizeMedium: '18px'
  },
  Radio: {
    dotColorActive: 'var(--c-primary)',
    radioColorActive: 'var(--c-primary)',
    textColor: 'var(--c-text-base)'
  },
  Switch: {
    railColorActive: 'var(--c-primary)',
    buttonColor: '#fff'
  },
  Tree: {
    nodeTextColor: 'var(--c-text-base)',
    nodeTextColorActive: 'var(--c-primary)',
    arrowColor: 'var(--c-text-tertiary)',
    nodeColorActive: 'var(--c-primary-faded)'
  },
  Empty: {
    textColor: 'var(--c-text-tertiary)',
    iconColor: 'var(--c-text-tertiary)'
  },
  Progress: {
    railColor: 'var(--c-border)',
    color: 'var(--c-primary)',
    textColor: 'var(--c-text-secondary)'
  },
  Spin: {
    color: 'var(--c-primary)',
    textColor: 'var(--c-text-secondary)'
  },
  Slider: {
    fillColor: 'var(--c-primary)',
    fillColorHover: 'var(--c-primary-hover)',
    railColor: 'var(--c-border)',
    handleColor: 'var(--c-primary)',
    dotColor: 'var(--c-primary)'
  },
  DatePicker: {
    borderRadius: '8px',
    border: 'var(--c-border)',
    borderHover: 'var(--c-primary)',
    borderFocus: 'var(--c-primary)',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    itemColorActive: 'var(--c-primary)',
    itemTextColorActive: '#fff',
    panelColor: 'var(--c-bg-elevated)',
    panelBoxShadow: 'var(--shadow-md)'
  },
  Drawer: {
    borderRadius: '0',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '600'
  },
  Table: {
    borderRadius: '8px',
    thColor: 'var(--c-bg)',
    thTextColor: 'var(--c-text-secondary)',
    tdColor: 'var(--c-bg-card)',
    tdTextColor: 'var(--c-text-base)',
    borderColor: 'var(--c-border)'
  },
  Dialog: {
    borderRadius: '12px',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-lg)'
  },
  Popover: {
    borderRadius: '8px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)',
    borderColor: 'var(--c-border)'
  },
  Collapse: {
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '500',
    arrowColor: 'var(--c-text-secondary)',
    dividerColor: 'var(--c-border)'
  },
  Badge: {
    color: 'var(--c-error)',
    textColor: '#fff'
  }
}
