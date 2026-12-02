export const roadTypeLabels: Readonly<Record<string, string>> = {
  urban: 'Міська дорога',
  highway: 'Автомагістраль',
  arterial: 'Магістральна вулиця',
  residential: 'Житлова вулиця',
  pedestrian: 'Пішохідна зона',
};

export const forecastStatusLabels: Readonly<Record<string, string>> = {
  pending: 'Очікує',
  processing: 'Обробляється',
  completed: 'Завершено',
  failed: 'Помилка',
  cancelled: 'Скасовано',
};

export const modelTypeLabels: Readonly<Record<string, string>> = {
  arima: 'ARIMA',
  prophet: 'Prophet',
  lstm: 'LSTM',
  transformer: 'Трансформер',
  linear_regression: 'Лінійна регресія',
  random_forest: 'Випадковий ліс',
  gradient_boosting: 'Градієнтний бустинг',
  ensemble: 'Ансамбль моделей',
};


export const modelNameLabels: Readonly<Record<string, string>> = {
  arima_v1: 'ARIMA',
  linear_v1: 'Лінійний тренд',
  moving_avg_v1: 'Ковзне середнє',
  exp_smoothing_v1: 'Експоненційне згладжування',
  rf_v1: 'Випадковий ліс',
};
