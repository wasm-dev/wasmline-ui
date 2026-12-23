import * as echarts from 'echarts/core'
import { BarChart, PieChart, HeatmapChart, TreemapChart, SunburstChart } from 'echarts/charts'
import {
  TooltipComponent,
  LegendComponent,
  GridComponent,
  TitleComponent,
  VisualMapComponent,
  AriaComponent,
} from 'echarts/components'
import { CanvasRenderer } from 'echarts/renderers'

echarts.use([
  BarChart,
  PieChart,
  HeatmapChart,
  TreemapChart,
  SunburstChart,
  TooltipComponent,
  LegendComponent,
  GridComponent,
  TitleComponent,
  VisualMapComponent,
  AriaComponent,
  CanvasRenderer,
])

export default echarts
