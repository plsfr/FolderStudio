import iconNames from '../assets/icon-names.ru.json'
import {createContext,useContext} from 'react'
export type Language='en'|'ru'
export const LanguageContext=createContext<Language>('en')
const english:Record<string,string>={
 'Настройки оформления':'Appearance controls',
 'Права':'Access','Администратор':'Administrator','Обычный пользователь':'Standard user',
 'Цвет папки':'Folder color','Цвет значка':'Symbol color','Выбранные папки':'Selected folders',
 'Пресеты':'Presets','История':'History','Настройки':'Settings','Импорт изображения':'Import image',
 'Результаты':'Results','Сохранить пресет':'Save preset','Переименовать':'Rename','Создать копию':'Duplicate',
 'Закрыть':'Close','Выберите папки':'Choose folders','Выберите папки или перетащите их сюда':'Choose folders or drop them here',
 'Очистить выбор':'Clear selection','Добавить':'Add','Выбрать папку':'Select folder','Предпросмотр папки':'Folder preview',
 'Выберите папку или перетащите её сюда':'Select a folder or drop it here',
 'Изображение':'Image','Значок':'Symbol','Выбрать значок':'Choose symbol','Убрать значок':'Remove symbol',
 'Исходный':'Original','Авто':'Auto','Оригинал':'Original','Сбросить параметры значка':'Reset symbol',
 'Контраст':'Contrast','Размер':'Size','Прозрачность':'Opacity','По горизонтали':'Horizontal','По вертикали':'Vertical',
 'Отменить':'Undo','Отмена':'Cancel','Восстановить':'Restore','Применить':'Apply','Отменить последнее изменение':'Undo last change',
 'Убрать':'Remove','Добавить папки':'Add folders','Значок на папке':'Symbol on folder','Вся иконка':'Entire icon',
 'Тема':'Theme','Тёмная':'Dark','Светлая':'Light','Системная':'System','Шрифт':'Font','Шаблон':'Template',
 'Классический':'Classic','Меню Проводника':'Explorer context menu',
 'В Windows 11 команда доступна через «Показать дополнительные параметры».':'On Windows 11, use “Show more options” to find the command.',
 'Данные и значки · %LOCALAPPDATA%\\FolderStudio':'Data and icons · %LOCALAPPDATA%\\FolderStudio',
 'История пока пуста':'No folder history yet','Сохранено':'Applied','Отменено':'Reverted','Открыть':'Open','До изменения':'Restore before change',
 'Сохранить текущий':'Save current','Импорт':'Import','По умолчанию':'Default','Выбрать':'Select',
 'Дублировать':'Duplicate','Экспорт':'Export','Удалить':'Delete','Название':'Name','Сохранить':'Save',
 'Поиск значков':'Search icons','Очистить':'Clear','Категория':'Category','Все категории':'All categories',
 'Уменьшить значки':'Smaller icons','Увеличить значки':'Larger icons','Все':'All','Избранное':'Favorites','Недавние':'Recent',
 'Значки':'Icons','Ничего не найдено':'No icons found','Добавляйте значки в избранное кнопкой со звездой':'Use the star button to save favorites',
 'Здесь появятся выбранные значки':'Your recent icons will appear here','Добавить или убрать из избранного':'Toggle favorite',
 'Насыщенность и яркость':'Saturation and brightness','Оттенок':'Hue','Пипетка':'Eyedropper',
 'Удалить из сохранённых':'Remove saved color','Сохранить цвет':'Save color','Модель цвета':'Color model',
 'Основные':'Colors','Пастельные':'Pastels','Глубокие':'Deep','Мои':'Saved',
 'Свой рисунок':'Custom image','Без значка':'No symbol',' · копия':' · copy','Загрузка Folder Studio…':'Loading Folder Studio…',
 'Дождитесь окончания операции или отмените её.':'Wait for the current operation to finish or cancel it.',
 'Защищённая папка. Выберите личную папку.':'Protected folder. Select a personal subfolder.',
 'Нет резервной копии. Если папка перемещена, выберите её по новому пути.':'No matching backup. If the folder moved, select it at its new location.',
 'Файл desktop.ini изменён другой программой. Проверьте резервную копию.':'desktop.ini changed outside Folder Studio. Review the backup before restoring.',
 'Поддерживаются только локальные диски.':'Only local fixed drives are supported.',
 'Ссылки и точки соединения не поддерживаются.':'Links and junctions are blocked.',
 'Операционные системы':'Operating systems','Числа':'Numbers','Латиница':'Latin alphabet','Кириллица':'Cyrillic alphabet',
 'Греческие буквы':'Greek alphabet','Хирагана':'Hiragana','Катакана':'Katakana','Иероглифы':'CJK characters',
 'Архитектуры и форматы':'Architectures and formats','Папки и архивы':'Folders and archives','Файлы':'Files',
 'Документы':'Documents','Разработка':'Development','Компьютеры и устройства':'Computers and devices',
 'Программы':'Software','Сети и интернет':'Networking','Безопасность':'Security','Музыка и звук':'Music and audio',
 'Фотография':'Photography','Видео и кино':'Video and cinema','Воспроизведение':'Playback','Игры':'Gaming',
 'Дизайн':'Design','Общение':'Communication','Задачи и время':'Tasks and time','Образование':'Education',
 'Бизнес':'Business','Растения и природа':'Plants and nature','Животные':'Animals','Погода':'Weather',
 'Путешествия':'Travel','Транспорт':'Transport','Еда и напитки':'Food and drinks','Здоровье':'Health',
 'Спорт':'Sports','Люди':'People','Одежда':'Clothing','Дом и мебель':'Home and furniture','Здания':'Buildings',
 'Инструменты':'Tools','Стрелки':'Arrows','Фигуры и символы':'Shapes and symbols','Системные действия':'System actions',
 'Бренды':'Brands','Другие символы':'Other symbols'
}
const russianErrors:Record<string,string>={
 'Administrator permission is required. Confirm the Windows UAC prompt.':'Нужны права администратора. Подтвердите запрос UAC в Windows.',
 'Administrator request was cancelled':'Запрос прав администратора отменён',
 'Administrator operation could not finish. Run Folder Studio as administrator with the same Windows account.':'Не удалось завершить операцию. Запустите Folder Studio от имени администратора под той же учётной записью Windows.',
 'The administrator must use the same Windows account':'Используйте ту же учётную запись Windows для запуска с правами администратора',
 'Select a folder, not a drive root':'Выберите папку, а не корень диска',
 "Folder Studio's data directory cannot be customized":'Нельзя изменять папку данных Folder Studio',
 'desktop.ini has unsupported file attributes':'У файла desktop.ini неподдерживаемые атрибуты',
 'Another operation is running':'Уже выполняется другая операция',
 'Choose an absolute local path':'Выберите полный путь к локальной папке',
 'Wrong file type':'Неподходящий тип файла',
 'Invalid image ID':'Недопустимый идентификатор изображения',
 'Image hash mismatch':'Изображение повреждено',
 'File is too large':'Файл слишком большой',
 'Image too large':'Изображение слишком большое',
 'Image must be under 16 MB':'Размер изображения должен быть меньше 16 МБ',
 'Unsupported image':'Этот формат изображения не поддерживается',
 'Expected #RRGGBB':'Введите цвет в формате #RRGGBB',
 'Invalid appearance or unavailable symbol':'Некорректное оформление или недоступный значок',
 'Select 1–10,000 folders':'Выберите от 1 до 10 000 папок',
 'Use a name of 1–80 characters':'Название должно содержать от 1 до 80 символов',
 'Invalid settings':'Не удалось проверить настройки',
 'Invalid color':'Некорректный цвет',
 'Invalid SVG':'Некорректный SVG',
 'Empty SVG':'SVG не содержит изображения',
 'Only static SVG shapes and gradients are supported':'Поддерживаются статические фигуры и градиенты SVG',
 'External resources and scripts are prohibited':'Внешние ресурсы и скрипты в SVG не поддерживаются',
 'Unsupported preset format':'Этот формат пресета не поддерживается',
 'Missing image':'В пресете отсутствует изображение',
 'Invalid image in preset':'Изображение в пресете повреждено',
 'Unexpected filename extension':'Выберите подходящее расширение файла',
 'desktop.ini is read-only or has unsupported attributes':'Файл desktop.ini доступен только для чтения или имеет неподдерживаемые атрибуты',
 'Folder changed during the operation':'Папка была изменена во время операции',
 'Restart Folder Studio to recover the previous change':'Перезапустите Folder Studio для восстановления предыдущей операции',
 'Linked files are blocked':'Файлы со ссылками не поддерживаются',
 'Existing asset is damaged':'Сохранённый файл значка повреждён'
}
const names:Record<string,string>=iconNames
const reverseEnglish=Object.fromEntries(Object.entries(english).map(([ru,en])=>[en,ru]))
export function translate(text:string,language:Language):string {
 if(text.startsWith('progress|')){
   const [,done,total,stopped]=text.split('|')
   return (stopped==='true'?(language==='ru'?'Остановлено · ':'Stopped · '):'')+
     (language==='ru'?'Готово '+done+' из '+total:'Done '+done+' of '+total)
 }
 if(language==='ru'){
   return russianErrors[text]||reverseEnglish[text]||names[text]||text
 }
 return english[text]||text
}
export function useI18n(){
 const language=useContext(LanguageContext)
 return {language,t:(text:string)=>translate(text,language)}
}

export function iconName(id:string,language:Language):string{
 if(id.startsWith('@'))return translate('Свой рисунок',language)
 if(!id)return translate('Без значка',language)
 if(id==='6:windows-11')return 'Windows 11'
 if(id.startsWith('6:tech-'))return id.slice(7)
 const name=id.split(':')[1]?.replaceAll('-',' ')||id
 return language==='ru'?(names[name]||name):name
}
